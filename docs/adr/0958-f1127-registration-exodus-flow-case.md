# ADR 0958: F-1127 registration: Exodus II meshes in the flow case, rcfd check-mesh and rcfd convert

Status: **REGISTERED 2026-11-30, written before any code of F-1127 and before any run of its checks.** Before this text
nothing of F-1127 was written in the repository and nothing was run: the files under "What was read" were read. Results go
in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1127-exodus-flow-case.md` ([the brief](briefs/f1127-exodus-flow-case.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1127-exodus-flow-case`, at the
brief's commit 136935a8 (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f1127-exodus-flow-case-scratch`. Parent: [ADR 0951](0951-f1036-registration-exodus-classic-reader.md),
its question 1 answered (a).

Size (agent): done; 0; 0; 2; 150000

## The item

The acceptance of F-1127, read from `docs/roadmap.json` with a script (the item's record only):

> Every limit not stated here is registered in the ADR before the run. The flow case's mesh.file, rcfd check-mesh and rcfd convert read an Exodus II file (netCDF classic or 64-bit offset) through rcfd_io::exodus, recognised by its CDF magic before the Fluent and Gmsh dispatch; the samples of ADR 0951 built through a flow case give the topology of their Gmsh twins bit for bit; every file another reader reads today keeps its path and its content_hash, and baseline_hashes.rs and the case and mesh hash tables pass unedited.

Clauses: **c1** the flow case's `mesh.file` reads an Exodus II file (classic or 64-bit offset) through `rcfd_io::exodus`,
recognised by its CDF magic before the Fluent and Gmsh dispatch; **c2** `rcfd check-mesh` does the same; **c3** `rcfd
convert` does the same; **c4** the samples of ADR 0951 built through a flow case give the topology of their Gmsh twins bit
for bit; **c5** every file another reader reads today keeps its path and its `content_hash`; **c6** `baseline_hashes.rs`
and the case and mesh hash tables pass unedited.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, before any other work; ADR 0951 in full (the reading list); the
[tolerance table](../process/tolerances.md) rows "Bit-identity of default output" and "Same discrete problem by two
routes". Code, at 136935a8:

- `crates/rcfd-io/src/exodus.rs` lines 1 to 95 (`claims`: true for a file starting with `CDF` or with the extension `.exo`
  or `.e`; `read_file`, `read_file_with_report`, `ExodusReport` with `notes`) and line 251 (a file without the magic is
  refused: `not a netCDF classic or 64-bit-offset file (no 'CDF' magic)`); the samples of ADR 0951 in
  `crates/rcfd-io/tests/data` (`exodus_*`, the twins `exodus_cantilever_hex8.msh` and `exodus_tet_two_blocks.msh`) and
  `crates/rcfd-io/tests/exodus_f1036.rs` lines 1 to 90 (its `topology_differences`).
- `crates/rcfd-io/src/lib.rs` lines 43 to 69 (`read_msh_with_notes`: Fluent when the first non-blank byte is `(` or the
  file starts with gzip's or HDF5's signature, else Gmsh); `crates/rcfd-io/src/gmsh.rs` lines 235 to 335 (the reader takes
  whitespace-separated tokens and refuses a first token that does not start with `$`: `unexpected token`);
  `crates/rcfd-io/src/fluent.rs` lines 640 to 655 (gzip and HDF5 refused).
- `crates/rcfd-api/src/sim.rs` lines 686 to 728 (`build_mesh` and `build_untransformed_mesh`: a folder is read as
  OpenFOAM, a file with the native magic by `native_mesh`, every other file by `read_msh_file`; errors become a diagnostic
  at `mesh.file` naming the path; `mesh.scale` 1 and no `[mesh.transform]` return the mesh as read);
  `crates/rcfd-api/src/mesh_preview.rs` lines 128 to 145 and 337 to 418 (`cell_estimate` for a file: Fluent or Gmsh
  scanned, `None` for a first token that is not a section, so the caller builds); `crates/rcfd-api/tests/native_mesh_f1087.rs`
  lines 1 to 80 and 648 to 688 (`h1_files_without_the_magic_keep_their_content_hash`, the flow case built from a case text
  with `Case::parse_toml_in`).
- `crates/rcfd-cli/src/main.rs` lines 105 to 135 (the help of `check-mesh` and `convert`) and 808 to 950 (`read_mesh`: a
  folder as OpenFOAM, the extensions `msh` and `cas` through `read_msh_with_notes` with its notes on stderr, Plot3D by
  `convert_formats::is_plot3d`, `toml` and `json` as a case through `build_mesh`, anything else refused with `cannot tell
  the mesh format of ...`; `cmd_check_mesh`; `cmd_convert`, which calls `convert_formats::try_convert` and then
  `read_mesh`); `crates/rcfd-cli/src/convert_formats.rs` lines 1 to 110 (`ext` lower-cases the extension; `is_plot3d` is
  `x`, `xyz`, `p3d`, `grd`; an `.stl` input is handled before `read_mesh`); the heads of `crates/rcfd-cli/tests/cli.rs`,
  `formats.rs` and `fluent.rs` (the binary run by `env!("CARGO_BIN_EXE_rcfd")`).
- `docs/mesh-import.md`, section "Exodus II (F-1036)" (it says a flow case does not read Exodus files yet).

No outside source is needed: the netCDF magic and the Exodus mapping are ADR 0951's (its sources S1 to S6, read and located
there), and this item only routes files to that reader. Arithmetic beforehand: none.

## Design

**D1, what a file with the magic is.** The netCDF magic is the three bytes `CDF` at the start of the file (ADR 0951 S1,
`magic = 'C' 'D' 'F' VERSION`). The test is `starts_with(b"CDF")` on the file's first bytes, the magic part of
`exodus::claims`; the reader itself then reads `VERSION` 1 and 2 and refuses 5 and anything else with its own message.

**D2, no file read today changes path.** A file starting with `CDF` is refused today by both readers it could reach: the
Fluent branch needs a first non-blank `(`, gzip's or HDF5's signature, none of which starts with `C`; the Gmsh reader's first
token then starts with `C`, not `$`, and is refused as `unexpected token`. So routing such files to the Exodus reader changes
no file that is read today; it changes only the message of files that are refused today. The checks F2 and C3 test this
on every sample of `crates/rcfd-io/tests/data` and on renamed copies.

**D3, the flow case** (`sim.rs`, `build_untransformed_mesh`): after the folder and native-magic branches and before
`read_msh_file`, a file that starts with `CDF` (D1) is read by `rcfd_io::exodus::read_file`; its error becomes the same
`mesh.file` diagnostic `<path>: <error>` as the other readers'. The dispatch is by the magic alone, not by the extension
(`exodus::claims` is not used here): a Gmsh file named `.e` or `.exo` is read by Gmsh today and keeps that path. `mesh.scale`
and `[mesh.transform]` then apply as to any file. The mesh keeps the node sets the reader gives it (they are an annotation;
the flow solver does not use them).

**D4, `rcfd check-mesh` and `rcfd convert`** (`main.rs`, `read_mesh`, which both commands use): after the folder branch and
before the `msh`/`cas` branch, a file is read by `rcfd_io::exodus::read_file_with_report`, with each note printed to
stderr as `note: <note>` as for `.msh`, when its extension is `exo` or `e` (any letter case), or when it starts with `CDF`
and is not one that a later branch takes by its name (Plot3D by `is_plot3d`, `toml`, `json`). Every file with the extension
`exo` or `e`, and every file with the magic outside those branches, was refused by `read_mesh` until now (`cannot tell the
mesh format`, or refused by the Fluent or Gmsh reader as in D2), so no file read today changes path. A file with the
extension `.exo` or `.e` that is not netCDF (a netCDF-4 file, a Gmsh file so named) gets the Exodus reader's refusal, which
for netCDF-4 names ADR 0048 D7. The help text of the two commands and the message `cannot tell the mesh format` are not
changed (open question 1). Outputs: `check-mesh` and every `convert` output are made from the mesh as before, so an Exodus
file and its Gmsh twin give the same bytes (C1, C2).

**D5, what is not edited.** `crates/rcfd-io/src/exodus.rs` and every other reader, `read_msh_with_notes`, the solid case,
the workspace, every existing test, golden and hash table. No new key, no new dependency, no new crate.

**D6, the topic page.** A paragraph "Exodus II in the flow case and the CLI (F-1127)" in `docs/mesh-import.md`, and the
sentence "A flow case does not read Exodus files yet." of the F-1036 section replaced by a pointer to it.

## Checks

Every check runs in the release profile, once, as registered. Each test prints its numbers and `met` or `MISSED` before its
one assertion. "Topology equal" means `MeshTopology` equal by `==` and the coordinates equal bit for bit. "The old path" of
a file in the flow case is: a file with the native magic its native reader, any other file `rcfd_io::read_msh_file`, the
error given as `<path>: <error>`.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| F1 | c1, c4 | flow cases `[mesh] source = "file"` built by `rcfd_api::sim::build_mesh` on `exodus_cantilever_hex8.exo` (classic), `exodus_cantilever_hex8_64.e` (64-bit offset) and `exodus_tet_two_blocks.exo`, against the flow case on the Gmsh twin and against `gmsh::read_file` of the twin: topology equal; the node sets equal to `exodus::read_file`'s; the content hash of the mesh rebuilt from its topology (`Mesh::from_topology`, no node sets) equal to the twin's; `mesh_preview::cell_estimate` of each Exodus case `None` (the caller builds) (`crates/rcfd-api/tests/exodus_flow_f1127.rs`, `f1_flow_case_builds_the_gmsh_twins`) | 0 differences in 3 of 3 | the acceptance (c4, "bit for bit"); the tolerance table, row "Same discrete problem by two routes", tightened to exact: the same numbers are read by two readers | 0 | 1 | code verification |
| F2 | c1, c5 | every file of `crates/rcfd-io/tests/data` that does not start with `CDF`, and copies in a temporary folder of `exodus_cantilever_hex8.msh` named `twin.exo` and `twin.e`: the flow case's outcome equals the old path's (both read: topology equal and `content_hash` equal; both refused: the same message); every file that starts with `CDF`, and copies of `exodus_cantilever_hex8.exo` and `exodus_cantilever_hex8_64.e` named `.msh`: the flow case's outcome equals `exodus::read_file`'s (topology and node sets equal, or the same message as `<path>: <error>`), and the refusal samples `exodus_wedge6.exo`, `exodus_cdf5_signature.exo` are refused naming `WEDGE6` and `CDF5` (`f2_dispatch_by_magic_keeps_every_other_path`) | all files as stated, 0 differences | the acceptance (c1 "by its CDF magic", c5); rule 3 | 0 | 1 | unchanged default output |
| C1 | c2, c4 | the binary: `rcfd check-mesh <f> --json` on the three Exodus samples, on a copy of `exodus_cantilever_hex8_64.e` named `.msh`, and on a case file `[mesh] source = "file"` naming `exodus_cantilever_hex8.exo`: exit code and stdout equal to those of the Gmsh twin (and of the case naming the twin) (`crates/rcfd-cli/tests/exodus_cli_f1127.rs`, `c1_check_mesh_reads_exodus`) | equal in 5 of 5 | the acceptance (c2, c4) | equal | 1 | code verification |
| C2 | c3, c4 | `rcfd convert` of the three Exodus samples and of their twins to `.vtu`, to an OpenFOAM folder and to `.dat`, each pair into same-named files of two folders: exit codes equal, every output file equal byte for byte, stdout equal after the input name (`c2_convert_reads_exodus`) | 9 of 9 pairs equal | the acceptance (c3, c4) | 9 of 9 | 1 | code verification |
| C3 | c2, c5 | negative controls of the binary: `check-mesh` of `exodus_netcdf4_signature.exo` exits 1 naming `ADR 0048 D7`; of `exodus_wedge6.exo` exits 1 naming `WEDGE6`; of `exodus_cdf5_signature.exo` exits 1 naming `CDF5`; of a copy of the twin named `twin.exo` exits 1 with the Exodus reader's `no 'CDF' magic`; of a file `x.vtk` exits 1 with `cannot tell the mesh format of`; of the twin `.msh` exits 0 with no `note:` line on stderr (`c3_cli_refusals_and_kept_paths`) | 6 of 6 as stated | the acceptance (c2, c5); ADR 0951 R1's messages | 6 of 6 | 1 | code verification |
| DE | c5, c6 | existing tests, unedited and passing: `--lib` of `rcfd-api`; the unit tests of the `rcfd` binary (`-p rcfd-cli --bins`); `rcfd-api` `native_mesh_f1087` (with `h1_files_without_the_magic_keep_their_content_hash`), `exodus_solid_f1036`, `case_hashes_w48u`, `w48v_case_hashes`, `case_facts_estimate_files_adr0844`; `rcfd-io` `exodus_f1036` and `gmsh_periodic_f1025` (with `dh_existing_samples_keep_their_hashes`); `rcfd-cli` `cli`, `formats`, `fluent` | 0 failed | rule 3; the tolerance table, row "Bit-identity of default output" | 0 failed | 1 | unchanged default output |
| B1 | c6 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3 | pass | 1 | unchanged default output |
| G1 | c5, c6 | `git diff --stat 136935a8` names no golden, no hash table, no test file that existed before, no `Cargo.toml` or `Cargo.lock`, not `crates/rcfd-io/src/exodus.rs` or any other reader, and neither `docs/roadmap.json` nor `docs/adr/index.md` | none | rule 3; rule 9; the brief (the reader stays unedited) | none | 1 | unchanged default output |

The documentation check `cargo test -p rcfd-cli --release --test docs_site`, fmt (`python scripts/fmt_check.py`) and
clippy (`--all-targets -- -D warnings`) of `rcfd-api` and `rcfd-cli` run as rule 7 asks; they are not rows of the decision.

## Negative controls and mutations (rule 16)

Negative controls are in F2 (the Gmsh twin renamed `.exo` and `.e` keeps the Gmsh path in the flow case; the refusal
samples) and C3 (the refusals, the unchanged message for `.vtk`, the twin without notes). Mutations, each run once on a
`git archive` copy of the branch tip in the scratch folder with `--target-dir target/mutation`, the diff checked with `git
diff --stat` and the mutated line reached:

| Id | Mutation | Expected to be caught by |
|---|---|---|
| M1 | the flow case's Exodus branch removed (a `CDF` file goes to `read_msh_file`) | F1 |
| M2 | the flow case dispatches by `exodus::claims` (extension too) instead of the magic | F2 (the twin named `.exo` and `.e` refused) |
| M3 | the flow case's magic test `starts_with(b"CDF\x01")` (classic only) | F1 (the 64-bit offset file) and F2 |
| M4 | the Exodus branch of the CLI's `read_mesh` removed | C1, C2 |

M1 is committed as `crates/rcfd-api/tests/exodus_flow_f1127.mutation.patch` (made with `git diff`), its first line `#
expect-fail: cargo test -p rcfd-api --release --target-dir target/mutation --test exodus_flow_f1127 --
f1_flow_case_builds_the_gmsh_twins`.

## Decision rule

Done for F-1127 if every clause holds in its registered run with no amendment, the defaults are bit-identical (DE, B1,
G1) and each mutation is caught by a registered check; partial otherwise.

## Not covered

- No flow solution is run on an Exodus mesh: the acceptance asks for the mesh as built; a run on the same topology and
  coordinates is the run on the twin.
- A netCDF-4 (HDF5) file named `.exo` in a flow case keeps today's path: the Fluent branch takes HDF5's signature and refuses
  it with its own HDF5 message, not with ADR 0048 D7 (open question 2). The CLI gives the Exodus reader's message for it.
- The help text of `check-mesh` and `convert` and the message `cannot tell the mesh format` do not name Exodus (open
  question 1).
- `mesh_preview::cell_estimate` gives no count for an Exodus file (the caller builds, as for any file it cannot scan).
- Node sets are carried on the flow case's mesh as read; a transform or partition rebuilds the mesh without them (ADR 0951
  D6).

## Open questions for the maintainer

1. **CLI help.** (a) An additive edit of the help lines of `check-mesh` and `convert` naming `.exo/.e (Exodus II)`, in a
   separate commit after the maintainer's word (rule 3's additive class); (b) leave the help as it is. Recommended: (a),
   since the commands now read the files. Not taken: it changes CLI help text (rule 6).
2. **netCDF-4 `.exo` in the flow case.** (a) Keep today's path (the Fluent HDF5 refusal); (b) send an HDF5 file with the
   extension `.exo` or `.e` to the Exodus reader for its ADR 0048 D7 message. Recommended: (b) in a small follow-up: the
   message would then name the missing HDF5 reader. Not taken: it goes beyond the acceptance's "by its CDF magic" (scope).

## Addendum 1: results (2026-11-30)

Every check below ran once, in the release profile, on the code of commit fef52299 (the two dispatch branches, the tests
and the paragraph of the topic page), with no amendment and no limit changed. fmt (`scripts/fmt_check.py rcfd-api
rcfd-cli`) and clippy (`-p rcfd-api -p rcfd-cli --all-targets -- -D warnings`) passed before the run.

| Id | Measured | Met |
|---|---|---|
| F1 | 3 of 3: the classic and 64-bit-offset cantilever (80 cells, 189 points) and the tetrahedral sample (12 cells) built through a flow case: 0 topology differences from the twin's flow case and from `gmsh::read_file`; node sets equal to the reader's (`root_n0`, `root_n1`; `nodeset_10`, `nodeset_20`); hash without node sets f38b4cff46016913 and 30c6d1a841640c90, equal to the twins'; `cell_estimate` None | met |
| F2 | 49 files: 39 without the magic (27 Gmsh `.msh` of the data folder, 6 `.inp`, 3 `.py`, the netCDF-4 signature sample, the twin named `twin.exo` and `twin.e`) with the old path's outcome (read with equal topology and content hash, as ADR 0936's table, or the same refusal; the twin copies read by Gmsh, hash f38b4cff46016913; the netCDF-4 sample keeps the Fluent HDF5 refusal); 10 with the magic with `exodus::read_file`'s outcome, the copies named `.msh` read as Exodus, `WEDGE6` and `CDF5` named; 0 native; 0 differences | met |
| C1 | 5 of 5: exit 0 and the same 775 (cantilever, both forms, the `.msh`-named copy, the case file) and 758 (tetrahedra) bytes of `--json` stdout as the twin; the reader's note on stderr | met |
| C2 | 9 of 9 pairs: `.vtu`, OpenFOAM folder (6 and 7 files) and `.dat` byte for byte equal to the twin's, exit 0, stdout equal after the input name | met |
| C3 | 6 of 6: netCDF-4 exit 1 naming ADR 0048 D7; `WEDGE6`; `CDF5`; `twin.exo` exit 1 with `no 'CDF' magic`; `x.vtk` exit 1 with `cannot tell the mesh format of`; the twin exit 0 with no note | met |
| DE | `rcfd-api --lib` 160 passed (4 ignored before this work); `rcfd-cli --bins` 1; `native_mesh_f1087` 8 (with H1); `exodus_solid_f1036` 2; `case_hashes_w48u` 1; `w48v_case_hashes` 0 (its one test ignored before this work); `case_facts_estimate_files_adr0844` 6 (26 ignored before this work); `exodus_f1036` 5; `gmsh_periodic_f1025` 6 (2 known misses ignored before this work, with `dh_existing_samples_keep_their_hashes`); `cli` 8, `formats` 2, `fluent` 2; 0 failed | met |
| B1 | `baseline_hashes` 3 passed, 0 failed (1 ignored before this work) | met |
| G1 | `git diff --stat 136935a8`: modified `crates/rcfd-api/src/sim.rs` (14 lines added), `crates/rcfd-cli/src/main.rs` (25 added), `docs/mesh-import.md`; added this ADR, the two test files, the mutation patch and the proposal; no golden, hash table, existing test, `Cargo.toml`, `Cargo.lock`, reader, `docs/roadmap.json` or `docs/adr/index.md` | met |

`cargo test -p rcfd-cli --release --test docs_site`: 2 passed, run before this addendum, which adds no link.

Mutations, each once on a `git archive` copy of commit fef52299 with `--target-dir target/mutation`, `git diff --stat` one
file and one line each, the mutated line reached as the failures show:

| Id | Caught by |
|---|---|
| M1 | F1 (0 of 3: the Exodus files go to the Gmsh reader and are refused) |
| M2 | F2 (`twin.exo` and `twin.e` refused by the Exodus reader where Gmsh reads them; the netCDF-4 sample's message changes) |
| M3 | F1 (the 64-bit-offset file refused by Gmsh) and F2 (3 differences) |
| M4 | C1 (1 of 5: only the case file, which goes through the flow case) and C2 (0 of 9) |

4 of 4 caught. M1 is committed as `crates/rcfd-api/tests/exodus_flow_f1127.mutation.patch` (commit ed668330). Deviations:
none. Not run: nothing registered was left out.

Size (actual): done; 0; 0; 2; 150000.

Decision by the registered rule: **done**. Every clause held in its registered run with no amendment, the defaults are
bit-identical (DE, B1, G1) and each of the 4 mutations was caught by a registered check.

The open questions 1 and 2 above stay open for the maintainer.

### For the lead: roadmap entries

> Status of F-1127: done.

> ADR 0958, 2026-11-30, done: the flow case reads a mesh.file that starts with the netCDF magic CDF through rcfd_io::exodus before the Fluent and Gmsh dispatch, and rcfd check-mesh and convert read .exo, .e and other CDF files the same way; ADR 0951's three samples give their Gmsh twins' topology with 0 differences through a flow case and the same check-mesh and convert bytes; 49 data files keep their paths and content hashes; 4 of 4 mutations caught.

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): question 1, option (a), entered as F-1138 (the help edit waits for the maintainer's word at its merge); question 2, option (b), entered as F-1139.

Merged at ebeab1d0.
