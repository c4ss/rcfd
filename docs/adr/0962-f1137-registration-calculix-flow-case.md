# ADR 0962: F-1137 registration: CalculiX .inp decks in the flow case, rcfd check-mesh and rcfd convert

Status: **REGISTERED 2026-11-30, written before any code of F-1137 and before any run of its checks.** Before this text
nothing of F-1137 was written in the repository and nothing was run: the files under "What was read" were read. Results go
in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1137-calculix-flow-case.md` ([the brief](briefs/f1137-calculix-flow-case.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1137-calculix-flow-case`, at
the brief's commit 00660586. Scratch folder `E:/projects/cfd/w49i-work/f1137-calculix-flow-case-scratch`. Parents:
[ADR 0954](0954-f1037-registration-calculix-inp-reader.md) (F-1037, its question 3 answered (a)) and
[ADR 0958](0958-f1127-registration-exodus-flow-case.md) (F-1127, the Exodus dispatch this item extends, and the form of
this registration).

Size (agent): done; 0; 0; 2; 130000

## The item

The acceptance of F-1137, read from `docs/roadmap.json` with a script (the item's record only):

> Every limit not stated here is registered in the ADR before the run. The flow case's mesh.file, rcfd check-mesh and rcfd convert read a file with the extension .inp through rcfd_io::calculix, in the dispatch F-1127 adds for Exodus; the decks of ADR 0954 built through a flow case give the topology of their Gmsh twins bit for bit; every file another reader reads today keeps its path and its content_hash, and baseline_hashes.rs and the case and mesh hash tables pass unedited.

Clauses: **c1** the flow case's `mesh.file` reads a file with the extension `.inp` through `rcfd_io::calculix`, in the
dispatch F-1127 adds for Exodus; **c2** `rcfd check-mesh` does the same; **c3** `rcfd convert` does the same; **c4** the
decks of ADR 0954 built through a flow case give the topology of their Gmsh twins bit for bit; **c5** every file another
reader reads today keeps its path and its `content_hash`; **c6** `baseline_hashes.rs` and the case and mesh hash tables
pass unedited.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, before any other work; ADR 0954 in full (the reading list); ADR
0958 in full (the form to follow, its design D1 to D6, its checks F1, F2, C1 to C3 and its results); ADR 0957 lines 90 to
150 (the every-face decks and their twins); the [tolerance table](../process/tolerances.md) rows "Bit-identity of default
output" and "Same discrete problem by two routes". Code, at 00660586:

- `crates/rcfd-io/src/calculix.rs` lines 1 to 80 (`EXTENSIONS = ["inp"]`, `claims`: the extension in any letter case;
  `read_file`, `read_file_with_report` with `CalculixReport::notes`; a deck that is not UTF-8 is refused). ADR 0954 D2: a
  data line before the first keyword is refused and empty lines are skipped, so every deck the reader reads has `*` as its
  first byte that is not blank (a keyword line or a `**` comment).
- `crates/rcfd-io/src/lib.rs` lines 43 to 69 (`read_msh_with_notes`: Fluent when the first byte that is not ASCII
  whitespace is `(` or the file starts with gzip's or HDF5's signature, else Gmsh, whose first token must start with `$`).
- `crates/rcfd-api/src/sim.rs` lines 694 to 743 (`starts_with_netcdf_magic`; `build_untransformed_mesh`: a folder as
  OpenFOAM, the native magic, then F-1127's `CDF` branch, then `read_msh_file`; errors become the diagnostic `mesh.file`,
  `<path>: <error>`); `crates/rcfd-io/src/native_mesh.rs` lines 731 to 740 and `container.rs` line 26 (the native magic
  is the 8 bytes `RCFDCASE`); `crates/rcfd-api/src/mesh_preview.rs` lines 134 to 145 and 337 to 418 (`cell_estimate` of a
  file whose first token is not a Gmsh section is `None`).
- `crates/rcfd-cli/src/main.rs` lines 811 to 858 (`is_exodus_input`: the extension `exo` or `e`, or the magic `CDF` on a
  file that is not Plot3D, `toml` or `json`; `read_mesh`: folder, Exodus, `msh`/`cas` by `read_msh_with_notes`, Plot3D,
  case file, else `cannot tell the mesh format of ...`); `crates/rcfd-cli/src/convert_formats.rs` lines 43 to 62
  (`try_convert` takes `.stl` inputs itself and reads every other input with `read_mesh`).
- The tests of F-1127: `crates/rcfd-api/tests/exodus_flow_f1127.rs` (all of it: `f1_flow_case_builds_the_gmsh_twins`,
  `f2_dispatch_by_magic_keeps_every_other_path`), its mutation patch, and `crates/rcfd-cli/tests/exodus_cli_f1127.rs` (all
  of it); `crates/rcfd-api/tests/native_mesh_f1087.rs` lines 648 to 688 (H1, a fixed list of twelve `.msh` files). The
  other tests that list `crates/rcfd-io/tests/data` (`f1022_region_role_eval` lists its own subfolder; the CLI test lists
  its output folders) were read at the lines that list it.
- `docs/mesh-import.md`, sections "Exodus II in the flow case and the CLI (F-1127)" and "CalculiX input decks (F-1037)"
  (its last sentence: "A flow case does not read `.inp` decks yet.").
- The data folder `crates/rcfd-io/tests/data` (57 entries): 15 files with the extension `.inp`, each with `*` as its first
  byte that is not blank (listed with a short script that printed their first bytes); 29 `.msh` files, all starting with
  `$MeshFormat`; no Fluent file.

No outside source is needed: the deck format is ADR 0954's (its source S1, the CalculiX ccx user manual 2.22, read and
located there), and this item only routes files to that reader. Arithmetic beforehand: none.

## Design

**D1, what a deck is.** A file is taken as a CalculiX deck when both hold: its extension is `inp` in any letter case
(`calculix::claims`, the acceptance's "a file with the extension .inp"), and its first byte that is not ASCII whitespace is
`*` (S1 section 7 and ADR 0954 D2: a deck starts with a keyword line or a `**` comment). The second test is what keeps every
other file on its path (D2); it reads the file's bytes up to the first one that is not blank.

**D2, no file read today changes path.** In the flow case a file with the extension `.inp` is read today by
`read_msh_file` (by its content), so the extension alone would move a Gmsh or Fluent file so named. A file whose first
byte that is not blank is `*` is refused today by every reader it can reach: the native magic starts with `R`, the netCDF
magic with `C`; the Fluent branch needs `(` or gzip's or HDF5's signature; the Gmsh reader's first token then starts with
`*`, not `$`, and is refused. So routing exactly the files of D1 to the CalculiX reader moves no file that is read today;
it changes only the outcome of files that are refused today. A Gmsh file named `.inp` keeps Gmsh, an Exodus file named
`.inp` keeps Exodus, and a deck named `.msh` keeps its refusal. F2 and C3 check this on every file of the data folder and
on renamed copies.

**D3, the flow case** (`sim.rs`, `build_untransformed_mesh`): after F-1127's `CDF` branch and before `read_msh_file`, a
file of D1 is read by `rcfd_io::calculix::read_file`; its error becomes the same diagnostic `mesh.file`, `<path>: <error>`,
as the other readers'. `mesh.scale` and `[mesh.transform]` then apply as to any file; the mesh keeps the deck's node sets
(the flow solver does not use them). The reader's notes are not shown, as F-1127's Exodus branch shows none.

**D4, `rcfd check-mesh` and `rcfd convert`** (`main.rs`, `read_mesh`, which both use): after F-1127's Exodus branch (so a
`CDF` file named `.inp` stays Exodus) and before the `msh`/`cas` branch, a file of D1 is read by
`rcfd_io::calculix::read_file_with_report`, each note printed to stderr as `note: <note>`, as for `.msh` and Exodus. Every
`.inp` file without the netCDF magic is refused by `read_mesh` today (`cannot tell the mesh format`), so no file read today
changes path; an `.inp` file that is not a deck by D1 keeps that refusal and its message. The help text of the two
commands and the message `cannot tell the mesh format` are not changed (F-1138 holds the help; open question 2).

**D5, what is not edited.** `crates/rcfd-io/src/calculix.rs` (another agent works on it, F-1136) and every other reader,
`read_msh_with_notes`, the solid case, the workspace, every existing test, golden and hash table. No new key, no new
dependency, no new crate.

**D6, ADR 0958's test F2.** `f2_dispatch_by_magic_keeps_every_other_path` lists every file of the data folder and expects
for each file without the `CDF` magic the outcome of `read_msh_file`. Its 15 `.inp` files are decks by D1, refused by
`read_msh_file` today and read (or refused with the CalculiX reader's message) through the flow case after this item, as
the acceptance asks. That existing test therefore fails after this item on exactly those 15 files, by the acceptance and
not by a change of any default. It is not edited here (rules 2 and 3); the edit it needs, the same comparison with
`calculix::read_file` for a file of D1 as it makes with the Exodus reader for a `CDF` file, is open question 1 and waits for
the maintainer's word; the branch cannot be merged before it. Row X1 registers the predicted failure exactly.

**D7, the topic page.** A section "CalculiX decks in the flow case and the CLI (F-1137)" in `docs/mesh-import.md`, and the
sentence "A flow case does not read `.inp` decks yet." replaced by a pointer to it.

## Checks

Every check runs in the release profile, once, as registered. Each new test prints its numbers and `met` or `MISSED`
before its one assertion. "Topology equal" means `MeshTopology` equal by `==` (its points included, so the coordinates
equal bit for bit). "Today's path" of a file in the flow case is: the native reader for a file with the native magic,
`exodus::read_file` for a file starting with `CDF`, else `rcfd_io::read_msh_file`, the error given as `mesh.file:
<path>: <error>`.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| F1 | c1, c4 | flow cases `[mesh] source = "file"` built by `rcfd_api::sim::build_mesh` on the hand-written decks of ADR 0954, `calculix_cantilever_hex8.inp` and `calculix_tet_two_blocks.inp`, and those of ADR 0957, `calculix_every_face_hex8.inp` and `calculix_every_face_tet4.inp`, each against the flow case on its Gmsh twin and against `gmsh::read_file` of the twin: topology equal; node sets equal to `calculix::read_file`'s; the content hash of the mesh rebuilt from its topology (`Mesh::from_topology`, no node sets) equal to the twin's; `cell_estimate` `None`. The Gmsh-written deck of ADR 0954, `calculix_gmsh_box.inp`, against the flow case on `calculix_gmsh_box.msh` by ADR 0954 I4's measures: faces, owner, neighbour, patches and face zones equal, cell zone `solid` equal to the twin's, cell zone `Volume1` of every cell, max abs coordinate difference over the bounding-box diagonal at most 1e-12; and its topology equal to `calculix::read_file`'s (`crates/rcfd-api/tests/calculix_flow_f1137.rs`, `f1_flow_case_builds_the_gmsh_twins`) | 0 differences in 4 of 4; the box as stated (1e-12) | the acceptance (c4, "bit for bit"); the tolerance table, row "Same discrete problem by two routes", tightened to exact as in ADR 0954 I1, and its `<= 1e-12` for the box, where only Gmsh's 14 against 17 significant digits separate the files (ADR 0954 I4, measured 2.04e-14) | 0; 2.04e-14 | 1; 49 | code verification |
| F2 | c1, c5 | every file of `crates/rcfd-io/tests/data`, and copies in a temporary folder: `exodus_cantilever_hex8.msh` as `gmsh_twin.inp`, `calculix_cantilever_hex8.inp` as `deck_upper.INP` and as `deck_named.msh`, `exodus_cantilever_hex8.exo` as `exodus_named.inp`, a small Fluent text as `fluent_named.inp`, and `calculix_tet_two_blocks.inp` with two blank lines and two spaces before it as `blank_led.inp`: for a file that is a deck by D1, the flow case's outcome equals `calculix::read_file`'s (topology and node sets equal, or the same message as `mesh.file: <path>: <error>`), and `calculix_c3d10.inp` is refused naming `C3D10`; for every other file, the outcome equals today's path (both read: topology and `content_hash` equal; both refused: the same message); files with the native magic are passed over (`f2_deck_dispatch_keeps_every_other_path`) | all files as stated, 0 differences | the acceptance (c1 "a file with the extension .inp", c5); rule 3 | 0 | 1 | unchanged default output |
| C1 | c2, c4 | the binary: `rcfd check-mesh <f> --json` on `calculix_cantilever_hex8.inp`, `calculix_tet_two_blocks.inp`, a copy of the first named `deck_upper.INP`, and a case file `[mesh] source = "file"` naming the first: exit code and stdout equal to those of the Gmsh twin (and of the case naming the twin); the stderr of the cantilever deck and of its copy has a `note:` line naming `*HEADING` (the reader's notes; the case file goes through the flow case, which prints none) (`crates/rcfd-cli/tests/calculix_cli_f1137.rs`, `c1_check_mesh_reads_inp`) | equal in 4 of 4 | the acceptance (c2, c4) | equal | 1 | code verification |
| C2 | c3, c4 | `rcfd convert` of the two decks and of their twins to `.vtu`, to an OpenFOAM folder and to `.dat`, each pair into same-named files of two folders: exit codes 0, every output file equal byte for byte, stdout equal after the input name (`c2_convert_reads_inp`) | 6 of 6 pairs equal | the acceptance (c3, c4) | 6 of 6 | 1 | code verification |
| C3 | c2, c5 | negative controls of the binary: `check-mesh` of `calculix_c3d10.inp` exits 1 naming `C3D10`; of a copy of `exodus_cantilever_hex8.msh` named `gmsh_twin.inp` exits 1 with `cannot tell the mesh format of` (unchanged); of a copy of `exodus_cantilever_hex8.exo` named `exodus_named.inp` exits 0 with the stdout of `exodus_cantilever_hex8.exo`; of a file `x.vtk` exits 1 with `cannot tell the mesh format of`; of the twin `exodus_cantilever_hex8.msh` exits 0 with no `note:` line (`c3_cli_refusals_and_kept_paths`) | 5 of 5 as stated | the acceptance (c2, c5); ADR 0954 R1's message | 5 of 5 | 1 | code verification |
| X1 | c5 | ADR 0958's `exodus_flow_f1127`, unedited: `f1_flow_case_builds_the_gmsh_twins` passes; `f2_dispatch_by_magic_keeps_every_other_path` fails, and its `MISSED` lines name exactly the 15 `.inp` files of the data folder (D6) and no other file | as stated | D6 (the acceptance moves exactly these files); rule 3 | as stated | 1 | unchanged default output |
| DE | c5, c6 | existing tests, unedited and passing: `--lib` of `rcfd-api`; the unit tests of the binary (`-p rcfd-cli --bins`); `rcfd-api` `native_mesh_f1087` (with H1), `calculix_solid_f1037`, `exodus_solid_f1036`, `case_hashes_w48u`, `w48v_case_hashes`, `case_facts_estimate_files_adr0844`; `rcfd-io` `gmsh_periodic_f1025` (with `dh_existing_samples_keep_their_hashes`) and `calculix_f1037`; `rcfd-cli` `cli`, `formats`, `fluent`, `exodus_cli_f1127` | 0 failed | rule 3; the tolerance table, row "Bit-identity of default output" | 0 failed | 1 | unchanged default output |
| B1 | c6 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3 | pass | 1 | unchanged default output |
| G1 | c5, c6 | `git diff --stat 00660586` names no golden, no hash table, no test file that existed before, no CLI help text, no `Cargo.toml` or `Cargo.lock`, not `crates/rcfd-io/src/calculix.rs` or any other reader, and neither `docs/roadmap.json` nor `docs/adr/index.md` | none | rule 3; rule 9; the brief (the reader unedited, the help held by F-1138) | none | 1 | unchanged default output |

The documentation check `cargo test -p rcfd-cli --release --test docs_site`, fmt (`python scripts/fmt_check.py`) and
clippy (`--all-targets -- -D warnings`) of `rcfd-api` and `rcfd-cli` run as rule 7 asks, fmt and clippy before the
registered checks; they are not rows of the decision.

## Negative controls and mutations (rule 16)

Negative controls are in F2 (the Gmsh twin, the Exodus file and the Fluent text named `.inp` keep their paths; the deck
named `.msh` keeps its refusal; the refused deck) and C3 (the refusals, the unchanged message for a non-deck `.inp` and for
`.vtk`, the twin without notes). Mutations, each run once on a `git archive` copy of the branch tip in the scratch folder
with `--target-dir target/mutation`, the diff checked with `git diff --stat` and the mutated line reached:

| Id | Mutation | Expected to be caught by |
|---|---|---|
| M1 | the flow case's deck branch removed (a deck goes to `read_msh_file`) | F1 |
| M2 | the flow case's test by the extension alone (the content test dropped) | F2 (`gmsh_twin.inp` refused by the CalculiX reader where Gmsh reads it; `fluent_named.inp`) |
| M3 | the flow case's test by the content alone (the extension test dropped) | F2 (`deck_named.msh` read where today's path refuses it) |
| M4 | the flow case's extension compared with its letter case (`== "inp"`) | F2 (`deck_upper.INP`) |
| M5 | the deck branch of the CLI's `read_mesh` removed | C1, C2 |

M1 is committed as `crates/rcfd-api/tests/calculix_flow_f1137.mutation.patch` (made with `git diff`), its first line `#
expect-fail: cargo test -p rcfd-api --release --target-dir target/mutation --test calculix_flow_f1137 --
f1_flow_case_builds_the_gmsh_twins`.

## Decision rule

Done for F-1137 if every clause holds in its registered run with no amendment, the defaults are bit-identical (DE, B1,
G1, and X1 as registered) and each mutation is caught by a registered check; partial otherwise. X1's failing test concerns
only files that ask for the new capability (D6); the merge waits for the maintainer's word on its edit (open question 1)
whatever the outcome.

## Not covered

- No flow solution is run on a deck: the acceptance asks for the mesh as built; a run on the same topology and
  coordinates is the run on the twin.
- The reader's notes are not shown for a flow case (as for Exodus); the CLI prints them.
- A deck with a byte-order mark or other bytes before its first `*` is not a deck by D1 and keeps today's path (refused).
- The help text of `check-mesh` and `convert` and the message `cannot tell the mesh format` do not name `.inp` (open
  question 2).
- Decks with 2D elements (F-1136, at work at the same time) take this path as they are read by the reader then; this item
  does not test them.

## Open questions for the maintainer

1. **ADR 0958's test F2.** (a) Edit `f2_dispatch_by_magic_keeps_every_other_path` so that a file that is a deck by D1 is
   compared with `calculix::read_file`'s outcome, as it compares a `CDF` file with the Exodus reader's (a change of an
   existing test, made at the merge after the maintainer's word); (b) keep F-1137 off main and the flow case without
   decks. Recommended (a): the test asserts the refusal of files the acceptance asks to read; every other file it checks
   keeps its expectation. Not taken: it edits an existing test (rules 2 and 3).
2. **CLI help.** (a) Add `.inp (CalculiX)` to the additive help edit of F-1138, after the maintainer's word; (b) leave the
   help as it is. Recommended (a), since the commands now read the files. Not taken: it changes CLI help text (rule 6), and
   the brief leaves the help to F-1138.

## Addendum 1: results (2026-11-30)

Every check below ran once, in the release profile, on the code of commit 6d76162b (the two dispatch branches, the tests
and the section of the topic page), with no amendment and no limit changed. fmt (`scripts/fmt_check.py rcfd-api
rcfd-cli`) and clippy (`--release -p rcfd-api -p rcfd-cli --all-targets -- -D warnings`) passed before the run. Lines
added: `crates/rcfd-api/src/sim.rs` 703 to 720 (`is_calculix_deck`) and 751 to 754 (the branch); `crates/rcfd-cli/src/main.rs`
827 to 843 and 859 to 864.

| Id | Measured | Met |
|---|---|---|
| F1 | 4 of 4 bit for bit: the cantilever deck (80 cells, 189 points), the tetrahedral deck (12), the every-face hexahedral (80) and tetrahedral (12) decks built through a flow case: 0 topology differences from the twin's flow case and from `gmsh::read_file`; node sets equal to `calculix::read_file`'s (`Nall`, `root_n0`, `root_n1`; `corner`, `x2`; `Nall`; none); hash without node sets equal to the twin's (f38b4cff46016913, 30c6d1a841640c90, 3ece64d469b83428, 02c6f2091e65a490); `cell_estimate` None. The Gmsh-written box: 1139 cells, 351 points, faces, owner and neighbour, patches and face zones equal, zone `solid` equal, `Volume1` every cell, max abs coordinate difference over the diagonal (2.4495) 2.040e-14 (limit 1e-12), 0 differences from `calculix::read_file` | met |
| F2 | 62 files: 17 decks (the 15 `.inp` files of the data folder, `deck_upper.INP`, `blank_led.inp`) with `calculix::read_file`'s outcome (15 read, `calculix_c3d10.inp` refused naming C3D10, `calculix_gmsh_surface_group.inp` refused naming CPS3 by both); 45 on today's path (29 `.msh`, 8 `.exo` and 1 `.e` by Exodus, 3 `.py`, `gmsh_twin.inp` read by Gmsh with hash f38b4cff46016913, `exodus_named.inp` read by Exodus, `fluent_named.inp` read by Fluent with 1 cell, `deck_named.msh` refused by Gmsh); 0 native; 0 differences | met |
| C1 | 4 of 4: exit 0 and the same 775 (cantilever, its `deck_upper.INP` copy, the case file) and 758 (tetrahedra) bytes of `--json` stdout as the twin; the note `keywords not read: *HEADING (line 2), ...` on stderr of the cantilever deck and its copy | met |
| C2 | 6 of 6 pairs: `.vtu`, OpenFOAM folder (6 and 7 files) and `.dat` byte for byte equal to the twin's, exit 0, stdout equal after the input name | met |
| C3 | 5 of 5: `calculix_c3d10.inp` exit 1 naming C3D10; `gmsh_twin.inp` exit 1 with `cannot tell the mesh format of`; `exodus_named.inp` exit 0 with the 367 bytes of `exodus_cantilever_hex8.exo`; `x.vtk` exit 1 with `cannot tell the mesh format of`; the twin exit 0 with no note | met |
| X1 | `exodus_flow_f1127`: `f1_flow_case_builds_the_gmsh_twins` passed (3 of 3); `f2_dispatch_by_magic_keeps_every_other_path` failed with 15 `MISSED` lines, exactly the 15 `.inp` files of the data folder (13 read through the flow case where `read_msh_file` refuses them, 2 refused with the CalculiX reader's message instead of Gmsh's), and no other file (its summary: 60 files, 15 differences) | met |
| DE | `rcfd-api --lib` 160 passed (4 ignored before this work); `rcfd-cli --bins` 1; `native_mesh_f1087` 8 (with H1); `calculix_solid_f1037` 2; `exodus_solid_f1036` 2; `case_hashes_w48u` 1; `w48v_case_hashes` 0 (its one test ignored before this work); `case_facts_estimate_files_adr0844` 6 (26 ignored before this work); `gmsh_periodic_f1025` 6 (2 known misses ignored before this work, with `dh_existing_samples_keep_their_hashes`); `calculix_f1037` 6; `cli` 8, `formats` 2, `fluent` 2, `exodus_cli_f1127` 3; 0 failed | met |
| B1 | `baseline_hashes` 3 passed, 0 failed (1 ignored before this work) | met |
| G1 | `git diff --stat 00660586`: modified `crates/rcfd-api/src/sim.rs` (22 lines added), `crates/rcfd-cli/src/main.rs` (23 added), `docs/mesh-import.md`; added this ADR, the two test files, the mutation patch and the proposal; no golden, hash table, existing test, CLI help text, `Cargo.toml`, `Cargo.lock`, reader, `docs/roadmap.json` or `docs/adr/index.md` | met |

Mutations, each once on a `git archive` copy of commit 6d76162b with `--target-dir target/mutation`, `git diff --stat` one
file each (M2 two lines added and one removed, the others one line), the mutated line reached as the failures show:

| Id | Caught by |
|---|---|
| M1 | F1 (0 of 4 and the box: the decks go to the Gmsh reader and are refused); F2 too (17 differences) |
| M2 | F2 (`gmsh_twin.inp` and `fluent_named.inp` refused by the CalculiX reader, `a data line before the first keyword`, where Gmsh and Fluent read them) |
| M3 | F2 (`deck_named.msh` read where today's path refuses it) |
| M4 | F2 (`deck_upper.INP` refused by Gmsh) |
| M5 | C1 (1 of 4: only the case file, which goes through the flow case) and C2 (0 of 6) |

5 of 5 caught. M1 is committed as `crates/rcfd-api/tests/calculix_flow_f1137.mutation.patch` (`git apply --check`
passes on the branch). The mutation copy was deleted afterwards. Deviations: none. Not run: nothing registered was left
out.

Size (actual): done; 0; 0; 2; 130000.

Decision by the registered rule: **done**. Every clause held in its registered run with no amendment, the defaults are
bit-identical (DE, B1, G1, and X1 as registered) and each of the 5 mutations was caught by a registered check. The merge
waits for the maintainer's word on the edit of ADR 0958's `f2_dispatch_by_magic_keeps_every_other_path` (open question
1): until it is edited, that existing test fails on the 15 `.inp` files, as X1 recorded.

The open questions 1 and 2 above stay open for the maintainer.

### For the lead: roadmap entries

> Status of F-1137: done.

> ADR 0962, 2026-11-30, done: the flow case's mesh.file, rcfd check-mesh and rcfd convert read a file with the extension .inp whose first character that is not blank is * through rcfd_io::calculix, after the Exodus magic and before the Fluent and Gmsh dispatch; the decks of ADR 0954 and 0957 give their Gmsh twins' topology with 0 differences through a flow case (the Gmsh-written box within 2.0e-14) and the same check-mesh and convert bytes; 62 files keep or take their paths as registered; 5 of 5 mutations caught; ADR 0958's test F2 needs the maintainer's edit before the merge (Q1).

## Answers of the maintainer (2026-12-04), written by the lead

Question 1: option (a), the edit of ADR 0958's test f2_dispatch_by_magic_keeps_every_other_path for decks is approved, the maintainer's answer of 2026-12-04 ("approve all recommendations", to the lead's decision brief of that day). It is merged before F-1139's edit of the same test.

## Addendum 2: the approved edit of ADR 0958's F2 and the checks after the merge of main (2026-12-04)

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead, after the maintainer's answer above.
Nothing above this addendum is changed.

**What was done.** `origin/main` (8aa82b72) was merged into the branch (merge commit 445ef609, no conflict). Then the edit
of question 1, option (a), was made alone in commit 59ac90bd: `crates/rcfd-api/tests/exodus_flow_f1127.rs` gains `is_deck`
(D1, written as in `calculix_flow_f1137.rs`) and, in `f2_dispatch_by_magic_keeps_every_other_path`, a branch after the
`CDF` branch that compares a file that is a deck by D1 with `calculix::read_file`'s outcome (node sets compared, as for a
`CDF` file); the import line names `calculix`. 20 lines added, 1 changed; nothing else of the test changes. No other
existing test, golden, hash table, ignored record or committed patch was edited. No limit was changed.

**Checks.** Each registered check ran once more, in the release profile, on 59ac90bd (the code of 6d76162b with main merged
and the approved edit). fmt (`scripts/fmt_check.py rcfd-api rcfd-cli`) and clippy (`--release -p rcfd-api -p rcfd-cli
--all-targets -- -D warnings`) passed before them.

| Id | Limit | Measured | Met | Kind |
|---|---|---|---|---|
| F1 | 0 differences in 4 of 4; the box within 1e-12 | 4 of 4 with 0 differences (80, 12, 80 and 12 cells; hashes without node sets f38b4cff46016913, 30c6d1a841640c90, 3ece64d469b83428, 02c6f2091e65a490 equal to the twins'); the box 1139 cells, 2.040e-14 of the diagonal | met | code verification |
| F2 | all files as stated, 0 differences | 62 files: 17 decks, 45 on today's path, 0 native; 0 differences | met | unchanged default output |
| C1 | equal in 4 of 4 | 4 of 4 | met | code verification |
| C2 | 6 of 6 pairs equal | 6 of 6 | met | code verification |
| C3 | 5 of 5 as stated | 5 of 5 | met | code verification |
| X1 (after the approved edit) | both tests of `exodus_flow_f1127` pass | `f1_flow_case_builds_the_gmsh_twins` 3 of 3; `f2_dispatch_by_magic_keeps_every_other_path` 60 files (35 on the old path, 10 with the magic, 15 decks compared with `calculix::read_file`, 0 native), 0 differences; 2 passed | met | unchanged default output |
| DE | 0 failed | `rcfd-api --lib` 160 passed (4 ignored before this work); `rcfd-cli --bins` 1; `native_mesh_f1087` 8; `calculix_solid_f1037` 2; `exodus_solid_f1036` 2; `case_hashes_w48u` 1; `w48v_case_hashes` 0 (1 ignored before); `case_facts_estimate_files_adr0844` 6 (26 ignored before); `gmsh_periodic_f1025` 6 (2 ignored before); `calculix_f1037` 6; `cli` 8, `formats` 2, `fluent` 2, `exodus_cli_f1127` 3; 0 failed | met | unchanged default output |
| B1 | pass | `baseline_hashes` 3 passed, 0 failed (1 ignored before this work) | met | unchanged default output |
| G1 | none | `git diff --stat origin/main HEAD` (main merged, so the base 00660586 of the registration is replaced by main): `sim.rs` 22 lines added, `main.rs` 23 added, `docs/mesh-import.md`, this ADR, the two new test files, the mutation patch, the proposal, and `exodus_flow_f1127.rs` (the approved edit, 20 added and 1 changed); no golden, hash table, CLI help, `Cargo.toml`, `Cargo.lock`, reader, `docs/roadmap.json` or `docs/adr/index.md`; `calculix_flow_f1137.mutation.patch` and `exodus_flow_f1127.mutation.patch` pass `git apply --check` | met | unchanged default output |

`cargo test -q -p rcfd-cli --release --test docs_site`: 2 passed. `python scripts/roadmap_proposals.py check --start 1143
docs/roadmap/proposals/0962-F-1137.json`: "F-1137: todo -> done". `python scripts/process_report.py --check`: one failure,
`docs/adr/index.md` not current (a generated file, the lead's, rule 9).

Mutations M1 to M5, each once on a `git archive` copy of 59ac90bd with `--target-dir target/mutation`, `git diff --stat`
one file each (M2 two lines added and one removed, the others one line):

| Id | Caught by |
|---|---|
| M1 | F1 (0 of 4 and the box) and F2 (17 differences) |
| M2 | F2 (`gmsh_twin.inp` and `fluent_named.inp` refused by the CalculiX reader) |
| M3 | F2 (`deck_named.msh` read where today's path refuses it) |
| M4 | F2 (`deck_upper.INP` refused by Gmsh) |
| M5 | C1 (1 of 4) and C2 (0 of 6) |

5 of 5 caught, as in Addendum 1. The mutation copy is deleted afterwards. Deviations: G1 is taken against `origin/main`
instead of 00660586, because main was merged first. Not run: nothing registered was left out.

Decision by the registered rule: **done**, unchanged from Addendum 1. The edit of ADR 0958's F2 that the merge waited for
is made, by the maintainer's answer, and that test passes. Question 2 (CLI help) has no answer in this ADR and stays with
F-1138.

### For the lead: roadmap entries

> Status of F-1137: done.

> ADR 0962, 2026-12-04, done: the flow case's mesh.file, rcfd check-mesh and rcfd convert read a file with the extension .inp whose first character that is not blank is * through rcfd_io::calculix, after the Exodus magic and before the Fluent and Gmsh dispatch; the decks of ADR 0954 and 0957 give their Gmsh twins' topology with 0 differences through a flow case (the Gmsh-written box within 2.0e-14) and the same check-mesh and convert bytes; 62 files keep or take their paths as registered; 5 of 5 mutations caught; ADR 0958's test F2 edited by the maintainer's answer (a) of 2026-12-04 and passing on 60 files.
