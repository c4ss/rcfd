# ADR 0944: F-1087 registration: a native region-annotated mesh file (.rcfdmesh) in the F-015 container

Status: **REGISTERED 2026-11-30, written before any code of F-1087 and before any run of its checks.** Before this text
nothing of F-1087 was written in the repository and nothing was run: the files under "What was read" were read. Results go
in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1087-native-mesh-file.md` ([the brief](briefs/f1087-native-mesh-file.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1087-native-mesh-file`, at the
brief's commit a0910767. Scratch folder `E:/projects/cfd/w49i-work/f1087-native-mesh-file-scratch`. Parent: the plan
[ADR 0942](0942-retiring-the-mesh-generator-enumeration-build-tools-feature-toggles-and-region-roles-plan.md) (key
`native-mesh-file`, its A3 and the equivalence checks E1 to E3; stage M0).

Size (agent): done; 0; 0; 1; 160000

## The item

The acceptance of F-1087, as the brief quotes it and as `docs/roadmap.json` holds it (the two texts were compared by a
search of both files, equal):

> Every limit not stated here is registered in the ADR before the run. A file meshes/<name>.rcfdmesh in the sectioned container of crates/rcfd-io/src/container.rs holds an rcfd_mesh::Mesh by mesh_to_bytes (raw IEEE-754 bits), optionally an rcfd_fem SolidMesh (node coordinates as bits, element blocks with their types including the mid-edge nodes of Tet10, node, element and surface sets), node sets of the finite-volume mesh, the provided structures a build records (lattice, layer stack, interface blocks, recipe counts) and the recipe as JSON. build_untransformed_mesh (crates/rcfd-api/src/sim.rs) reads it by its magic before the Fluent and Gmsh dispatch, and the solid case reads it for mesh.file with that extension (other extensions keep the message 'only Gmsh .msh files are read'). Checks: the mesh of every generator of case_schema() at its schema defaults and the solid box (hex8, tet4, tet10) and fan_blade meshes written and read back equal the originals bit for bit (content_hash, coordinates, patch kind, periodic partner and rotation, zones, sets, element connectivity and derived geometry); a file of a newer major version and a truncated file are refused with a located message; a file without the magic is read by today's readers with an unchanged content_hash. Defaults keep their bits: a case, mesh or call that does not use the new capability gives the bytes it gave before, and baseline_hashes.rs and the case and mesh hash tables pass unedited.

Clauses: **c1** the file is the F-015 container and holds the finite-volume `Mesh` by `mesh_to_bytes`; **c2** optionally a
`SolidMesh` (node bits, typed blocks with Tet10 mid-edge nodes, node, element and surface sets); **c3** node sets of the
finite-volume mesh; **c4** the provided structures (lattice, layer stack, interface blocks, recipe counts) and the recipe
as JSON; **c5** `build_untransformed_mesh` reads it by its magic before the Fluent and Gmsh dispatch; **c6** the solid case
reads it for a `mesh.file` with the extension `.rcfdmesh`, other extensions keep "only Gmsh .msh files are read"; **c7**
every generator of `case_schema()` at its schema defaults, and the solid box (hex8, tet4, tet10) and fan blade meshes,
round-trip bit for bit in every listed respect; **c8** a newer major version and a truncated file are refused with a
located message; **c9** a file without the magic is read by today's readers with an unchanged `content_hash`; **c10**
defaults keep their bits, `baseline_hashes.rs` and the case and mesh hash tables pass unedited.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full; ADR 0942 in full (A1 to A8, E1 to E3, the item list and the
answers of 2026-11-30); ADR 0936 (the registration form, and its table DH of the twelve Gmsh samples' `content_hash`,
which H1 below takes as its reference). Code, at a0910767:

- `crates/rcfd-io/src/container.rs` in full (413 lines): the frame `"RCFDCASE" | u32 version | u32 n_sections |` sections
  of `u32 name_len | name | u64 len | u64 fnv64 | payload` (lines 1 to 14, `to_bytes` 81 to 95, `from_bytes` 98 to 145,
  which refuses a bad magic, a version 0 or above `VERSION = 1`, a short read ("truncated file", with no offset), a checksum
  mismatch and trailing bytes); `mesh_to_bytes` and `mesh_from_bytes` (173 to 252: a JSON header with patches, zones and
  counts, then the points as raw `f64` bits and the four index arrays as `u64`, rebuilt by `Mesh::from_topology`);
  `save_case` and its section `meta` with `format = "rcfd-case"` (269 to 290).
- `crates/rcfd-io/src/lib.rs` in full: `read_msh_with_notes`, the Fluent and Gmsh dispatch by the first byte (lines 39 to
  59). `crates/rcfd-io/Cargo.toml`: dependencies `rcfd-core`, `rcfd-mesh`, `serde`, `serde_json`; the workspace's
  `serde_json` has the feature `float_roundtrip` (`Cargo.toml` line 34), so the JSON header's `f64` values (a periodic
  rotation's origin, axis and angle) are parsed back to the same value.
- `crates/rcfd-mesh/src/mesh.rs` lines 1 to 300 and 590 to 790: `PatchKind`, `Patch` (`periodic_with`, `rotation`),
  `PeriodicRotation`, `Zone`, `MeshTopology` (the serialised part), `Mesh` (topology plus derived geometry: face centres
  and area vectors, cell centres and volumes, cell-face lists), `from_topology` (derives all geometry, validates), and
  `content_hash`, which hashes points, faces, owners, neighbours, patch names, starts and sizes and zones, **not** patch
  kinds, periodic partners or rotations. The finite-volume `Mesh` has no node sets: c3's node sets are carried beside it.
- `crates/rcfd-fem/src/mesh.rs` lines 15 to 200 (`ElementKind`, Tet10's node order with mid-edge nodes 4 to 9 on
  `TET_EDGES`), 474 to 870 (`ElementBlock` with its `property` and `shell_orientation`, `FaceRef`, `SolidMesh` with fields
  `nodes`, `blocks`, `block_start`, `n_elements` and three `BTreeMap` sets, `PartialEq` derived; `new`, `add_block`, which
  validates each element and `det J > 0`, `set_block_property`, `set_shell_orientation`, `add_*_set`, the accessors),
  and the names of `element_volume`, `jacobians_at_nodes`, `face_area_vector`. `crates/rcfd-fem/src/builders.rs` lines 80
  to 215 (`hex_box`, `tet_box`, their sets `all` and the six faces) and 385 to 400 (`computer_fan_blade_tet10`).
  `crates/rcfd-fem/Cargo.toml`: it depends on `rcfd-core`, `rcfd-mesh`, `rcfd-linalg` (which depends on `rcfd-core` and
  `rayon`); none of them depends on `rcfd-io`, so `rcfd-io` may depend on `rcfd-fem` and the graph stays acyclic.
- `crates/rcfd-api/src/sim.rs` lines 520 to 945: `build_mesh` (688), `build_untransformed_mesh` (694 to 939; the file
  branch 696 to 715: a directory is OpenFOAM, anything else `rcfd_io::read_msh_file`, then `mesh.scale`), the generator
  match, `cylindrical_interface_blocks`, `sector_interface_angle` (598: `0 < sector_angle < 180` or refused),
  `sector_interface_pair`, `sliding_blocks`. `crates/rcfd-api/src/schema.rs` lines 60 to 230: the 16 generator names,
  `r_interface` default 0, `sector_angle` default 0. `crates/rcfd-api/src/sim/adapt.rs` lines 320 to 390 (`base_lattice`:
  `AmrMesh::new(coords, axes, max_level, patches)`); `crates/rcfd-mesh/src/adapt.rs` lines 75 to 95 (`AmrMesh`'s fields);
  `crates/rcfd-mesh/src/layering.rs` lines 20 to 80 (`LayerStack`, public fields) and 150 to 270 (`Section`,
  `ExtrudedStack`, public fields).
- `crates/rcfd-api/src/solid_case.rs` lines 800 to 890 (`fan`, `given`, the mesh checks: `need(mesh.file, ...)` for
  `source = file`) and 1150 to 1290 (`mesh`: a `mesh.file` whose extension is not `msh` is refused with
  "'<file>': only Gmsh .msh files are read" at line 1198; `build`, which adds the case's node sets to the mesh);
  `SolidSetup`, `SolidRun`, `SolidOutcome`, `run` (1761). The case file
  `crates/rcfd-api/tests/solid_cases/cantilever_tet10.toml` and the helpers of `crates/rcfd-api/tests/sb_solid_case.rs`
  lines 1 to 200.
- The existing cases that build the three generators which refuse at their schema defaults (below):
  `crates/rcfd-api/tests/exp_rot_pc.rs` lines 300 to 320 (`PC3_TEXT`, `annulus_3d_sector`),
  `crates/rcfd-api/tests/sliding_case_f303.rs` lines 28 to 45 (`annulus_3d_cylindrical_interface`) and
  `crates/rcfd-api/tests/sliding_sector_case_f711.rs` lines 28 to 75 (`annulus_3d_sector_cylindrical_interface`).
- The test files of the hash tables, by name: `crates/rcfd-api/tests/baseline_hashes.rs`, `case_hashes_w48u.rs`,
  `w48v_case_hashes.rs`; `crates/rcfd-io/tests/gmsh_samples.rs`. The [tolerance table](../process/tolerances.md). The
  registration lint of `scripts/process_report.py` (`checks_table`, `sec_r`).

**Arithmetic beforehand: the generators at their schema defaults.** Read from the code, not run: at the schema defaults
(`sector_angle = 0`, `r_interface = 0`) three of the 16 generators refuse by design. `annulus_3d_sector` refuses
`0 < sector_angle < 360` (`sim.rs` 877 to 882); `annulus_3d_cylindrical_interface` refuses an `r_interface` not strictly
between `r_in = 0.5` and `r_out = 10` (`sim.rs` 540 to 543); `annulus_3d_sector_cylindrical_interface` refuses
`sector_angle = 0` first (`sim.rs` 600 to 605). For these three there is no mesh "at its schema defaults". R1 below
checks that each refuses there, and round-trips instead the mesh of the case text an existing test builds with that
generator, fixed now (question 1).

No published source is needed: the format is a byte layout over the existing container and the existing encoder, and
equality is checked bit for bit. No vendor document was read or used (rule 4).

## Design

**D1. The file.** A `.rcfdmesh` file is the F-015 container (`Container::to_bytes`, magic `RCFDCASE`, container
version 1), with these sections; every one but `meta` is optional:

| Section | Payload |
|---|---|
| `meta` | JSON `{"format": "rcfd-mesh", "major": 1, "minor": 0}` |
| `fv/mesh` | the finite-volume `Mesh` by `mesh_to_bytes`, unchanged |
| `fv/node_sets` | node sets of the finite-volume mesh (D2's index lists) |
| `solid` | the `SolidMesh` (D3) |
| `provided/lattice` | `AmrMesh::new`'s inputs: three coordinate lists, the refined axes, `max_level`, six patches (D4) |
| `provided/layer_stack` | a `LayerStack` or an `ExtrudedStack`, all fields (D4) |
| `provided/interface_blocks` | JSON with the two interface patch names; the blocks in `provided/interface_blocks/a` and `/b`, each by `mesh_to_bytes` |
| `provided/recipe_counts` | JSON object of name to unsigned integer |
| `recipe` | the recipe as JSON text |

A file must hold `fv/mesh` or `solid` or both. Every `f64` is stored as its raw IEEE-754 bits: in binary payloads as
little-endian `u64`, in the JSON of D4 as the integer `f64::to_bits`, never as decimal text. Sections the reader does not
know (a later minor version) are kept and written back. The bytes are a function of the content: the container orders
sections by name, and every list is written in its stored order.

**D2. Index lists** (`fv/node_sets` and the sets of `solid`): a `u64` length, a JSON header `[{"name", "n"}, ...]` in
name order, then the members as `u64`, set after set. A member at or beyond the node count is refused, at write and at
read, naming the set.

**D3. The solid mesh.** A `u64` length, a JSON header (node count; per block its kind by `ElementKind::name` and its
connectivity length; the node, element and surface sets by name and size), then the node coordinates as bits, each block's
connectivity as `u64` (so a Tet10 keeps its ten nodes in the order of `TET_EDGES`), the node and element set members, and
each surface set as `(element, face)` pairs of `u64`. The reader rebuilds with `SolidMesh::new`, `add_block` (which
re-validates every element) and the `add_*_set` calls, so the result is the same value of `SolidMesh` (`block_start` and
`n_elements` are derived identically). A block with a `property` or a `shell_orientation` is refused at write with a
message naming the block: format 1 does not store them (they come from the case file today; see "Not covered").

**D4. Provided structures.** Plain records in `rcfd-io`, whose fields are those of the constructors that use them:
`Lattice { coords: [Vec<f64>; 3], axes: [bool; 3], max_level: u8, patches: [(String, PatchKind); 6] }` (the arguments of
`AmrMesh::new`), `LayerStackRecord::Planar(LayerStack)` or `::Extruded(ExtrudedStack)` (the `rcfd-mesh` types, every
field), `InterfaceBlocks { a: Mesh, a_patch: String, b: Mesh, b_patch: String }`, and `recipe_counts: BTreeMap<String,
u64>`. The recipe is a `serde_json::Value`. This item stores and reads them; which build records which is the business of
the family items (F-1088 on).

**D5. Reading, with located messages.** `rcfd_io::native_mesh::read_file(path)` first walks the frame itself: a file
shorter than a header, a section header or a payload it declares is refused with
"<path>: truncated at byte <file length>: <what> needs <n> bytes from byte <offset>" (`<what>` the header, or section
`<i>` of `<n>` with its name once read). A container version other than 1 is refused with
"<path>: byte 8: container version <v> ...". Then `Container::from_bytes` (its checksum message prefixed with the path),
then `meta`: a missing `meta` or a format other than `rcfd-mesh` is refused ("<path>: section 'meta': ... not an rcfd mesh
file"); a `major` above 1 is refused with "<path>: section 'meta': rcfd-mesh major version <m> is newer than this build
reads (1)"; a major of 0 likewise. A payload that does not decode is refused naming its section
("<path>: section 'solid': ..."). Writing goes through `Container::write_file` (temporary file, then rename).

**D6. The two readers of a case.** In `build_untransformed_mesh`, inside the existing file branch and after the directory
test: when the file's first eight bytes are `RCFDCASE` (a file that cannot be opened, or is shorter, is not a match and
takes today's path, so its error text is unchanged), it is read by D5 and its `fv/mesh` used, then `mesh.scale` as today.
A native file with no `fv/mesh` is refused at `mesh.file`. Every other file takes the unchanged call to
`rcfd_io::read_msh_file`. In the solid case's `mesh`, before the `msh` test: an extension `rcfdmesh` (any case, as `msh`
is compared) is read by D5 and its `solid` used (refused at `mesh.file` when absent), then `mesh.quadratic` as for a
`.msh`; any other extension keeps today's test and message.

**D7. Comparison.** `native_mesh::mesh_differences(a, b)` and `native_mesh::solid_differences(a, b)` return the list of
named differences, empty when equal: for meshes, `content_hash`, every coordinate's bits, `face_offsets`, `face_points`,
`owner`, `neighbour`, each patch's name, kind, start, size, `periodic_with` and the bits of its rotation's origin, axis
and angle, each cell and face zone, and the derived geometry (the bits of every face centre, face area vector, cell centre
and cell volume, and each cell's face list); for solid meshes, every node coordinate's bits, each block's kind,
connectivity, property and orientation, the three kinds of sets, and the derived geometry (the bits of every element's
`element_volume` and `jacobians_at_nodes`, and of `face_area_vector` of every face of every surface set). They are public
so that the E1 and E2 checks of the family items can use them.

Code: a new module `crates/rcfd-io/src/native_mesh.rs` (and a line in `crates/rcfd-io/src/lib.rs`), `rcfd-fem` added to
`crates/rcfd-io/Cargo.toml` (a workspace crate, not a third-party one; `Cargo.lock` gains that edge), the branches of D6 in
`crates/rcfd-api/src/sim.rs` and `crates/rcfd-api/src/solid_case.rs`, the test file
`crates/rcfd-api/tests/native_mesh_f1087.rs` with its committed mutation patch, and a paragraph in `docs/mesh-import.md`.

## Checks

The test file `crates/rcfd-api/tests/native_mesh_f1087.rs` (header `ADR 0944`, `F-1087`) writes its files under a
folder `meshes/` of a fresh directory in the system temporary folder. Each test prints its numbers and `met` or `MISSED`
per row before its one assertion. The registered run, once each, in the worktree with `CARGO_TARGET_DIR` the scratch
folder's `target` and `CARGO_BUILD_JOBS=8`:

1. `cargo test -p rcfd-api --release --test native_mesh_f1087 -- --test-threads=1 --nocapture` (R1 to R4, F1, F2, H1, N1);
2. `cargo test -p rcfd-io --release --lib` and `cargo test -p rcfd-api --release --lib` (DE);
3. `cargo test -p rcfd-io --release --test gmsh_samples` and `cargo test -p rcfd-api --release --test sb_solid_case
   --test case_hashes_w48u --test w48v_case_hashes` (DE);
4. `cargo test -p rcfd-api --release --test baseline_hashes` (B1).

The texts of the three generators that refuse at their defaults (R1), each `[mesh]` with these keys only:
`annulus_3d_sector`: `nx = 8, ny = 6, nz = 8, r_in = 0.5, r_out = 1.0, lz = 0.5, sector_angle = 40.0` (`PC3_TEXT` of
`exp_rot_pc.rs`); `annulus_3d_cylindrical_interface`: `nx = 144, ny = 8, nz = 1, nx_right = 120, ny_right = 8,
nz_right = 1, r_in = 1.0, r_interface = 1.5, r_out = 2.0, lz = 0.1` (`BASE` of `sliding_case_f303.rs`);
`annulus_3d_sector_cylindrical_interface`: the same with `nx = 24, nx_right = 20, sector_angle = 60.0` (`BASE` and the
generator lines of `sliding_sector_case_f711.rs`). The solid boxes: origin `(0.1, -0.2, 0.3)`, lengths `(2.0, 0.5, 0.25)`,
divisions `(4, 2, 2)`, by `hex_box`, `tet_box` and `upgrade_to_tet10` of `tet_box`; the fan blade
`computer_fan_blade_tet10(&ComputerFan::default(), 0, [12, 2, 8])` (the solid case's defaults, `solid_case.rs` 1210 to
1224).

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| R1 | c1, c5, c7 | every name of `allowed_values("mesh.generator")` of `case_schema()` (16 expected): the case `[mesh] generator = <name>` at its defaults (or, for the three above, the refusal at defaults and then the fixed text) built by `build_mesh`; written alone as `meshes/<name>.rcfdmesh`; (a) `read_file` gives a mesh with no `mesh_differences` from the original; (b) the case `[mesh] source = "file", file = "meshes/<name>.rcfdmesh"` built by `build_mesh` gives no differences either; (c) writing what was read gives the file's bytes again (`r1_every_generator_round_trips_and_reads_through_the_case`) | 16 of 16 generators, 0 differences, bytes equal; the 3 refuse at defaults | the acceptance (c7, "bit for bit"); the tolerance table, row "Bit-identity of default output" (exact) | 16 of 16, 0 | 1 | code verification |
| R2 | c2, c7 | hex8, tet4 and tet10 boxes and the fan blade, each written alone (`solid` only): `read_file` gives no `solid_differences` and an equal `SolidMesh` (`==`); the tet10 file holds 10 nodes per element; bytes equal on rewrite (`r2_solid_meshes_round_trip`) | 4 of 4, 0 differences, bytes equal | the acceptance (c2, c7); the tolerance table, row "Bit-identity of default output" | 4 of 4, 0 | 1 | code verification |
| R3 | c6 | `cantilever_tet10.toml` (its `[output]` table removed) run by `SolidCase::parse_toml_in`, `build` and `run`, against the same text with `[mesh]` replaced by `source = "file"`, `file = "meshes/cantilever_tet10.rcfdmesh"`, the file holding `upgrade_to_tet10(tet_box((0,0,0), (2.0,0.1,0.1), (40,2,2)))`: the built model meshes have no `solid_differences`, and the static displacements are equal bit for bit (`r3_solid_case_reads_the_native_file`) | 0 differences; displacement bits equal | the acceptance (c6); the tolerance table, row "Bit-identity of default output" | 0; equal | 1 | code verification |
| R4 | c3, c4 | one file with the cavity mesh at defaults, two node sets of it, the tet10 box, a lattice (x the 8 values `i / 7`, y the 4 values `i / 3`, z the values 0 and 0.1; axes refined x and y; `max_level` 2; the six patches of the cavity's `base_lattice`), a planar layer stack (`LayerStack::uniform(5, 0.3, [3, 2], [0.1, 0.2], 0.2, 1.5)` with its last plane moved by `1 / 3e3`), an extruded stack over `Section::rect([2, 2], [0.1, 0.2])`, the interface blocks of `annulus_3d_cylindrical_interface` (R1's text, by its two `annulus_3d` calls of `rcfd_mesh::gen`), recipe counts `{nx: 20, ny: 20}` and a recipe JSON with nested objects, arrays and the numbers `0.1` and `1 / 3`: every part read back equal (meshes by `mesh_differences`, `f64` fields by bits, the rest by `==`), bytes equal on rewrite; a second file with each structure alone, likewise (`r4_provided_structures_and_recipe_round_trip`) | all parts equal, bytes equal | the acceptance (c3, c4); the tolerance table, row "Bit-identity of default output" | equal | 1 | code verification |
| F1 | c8 | (a) the cavity file with `meta`'s major set to 2: refused by `read_file`, by the flow case (at `mesh.file`) and by the solid case (a tet10 file), each message containing the path, `section 'meta'` and `major version 2`; (b) the container version set to 2: the message contains the path, `byte 8` and `container version 2`; (c) every proper prefix (lengths 0 to n - 1) of the file of `box_mesh([2, 2, 1])` with the hex8 box of divisions `(1, 1, 1)`: each refused, none panics, each message containing the path, `truncated` and `byte <prefix length>`; (d) a file whose `solid` payload is cut by 8 bytes with a correct frame and checksum: the message contains `section 'solid'` (`f1_newer_major_and_truncated_files_are_refused_with_a_location`) | all refused, as stated; prefixes n of n | the acceptance (c8, "refused with a located message") | as stated | 1 | code verification |
| F2 | c5, c6, D3, D5 | negative controls: a case container of `save_case` given as `mesh.file` is refused naming `rcfd-case`; a native file without `fv/mesh` in a flow case, and without `solid` in a solid case, is refused at `mesh.file`; a solid case with `file = "meshes/x.vtk"` keeps the message `'meshes/x.vtk': only Gmsh .msh files are read`; writing a `SolidMesh` with a block property, a node set member out of range, or a file with neither mesh is refused naming the cause (`f2_other_containers_and_extensions_are_refused`) | each refused, as stated | the acceptance (c6, the message kept); rule 3 | as stated | 1 | code verification |
| H1 | c9 | the twelve Gmsh samples of `crates/rcfd-io/tests/data` read through a flow case's `mesh.file` by `build_mesh`: `content_hash` against ADR 0936's table DH (recorded at e2943556) (`h1_files_without_the_magic_keep_their_content_hash`) | equal, 12 of 12 | the acceptance (c9); the tolerance table, row "Bit-identity of default output" | equal | 1 | unchanged default output |
| N1 | D7 | negative controls of the comparators, each on the cavity mesh or the tet10 box: one coordinate one unit in the last place up; a patch kind changed; a rotation angle one unit in the last place up (on R1's `annulus_3d_sector` mesh); two mid-edge nodes of one Tet10 swapped; a surface-set face changed; one solid node one unit in the last place up: each gives a non-empty difference list naming the part (`n1_comparators_see_one_unit_in_the_last_place`) | 6 of 6 seen | rule 16 (a check that cannot fail is no check) | 6 of 6 | 1 | code verification |
| DE | c9, c10 | the existing tests unedited and passing: `rcfd-io` and `rcfd-api` `--lib`; `gmsh_samples`; `sb_solid_case`; `case_hashes_w48u`; `w48v_case_hashes` | 0 failed | rule 3; the acceptance (c10) | 0 failed | 1 | unchanged default output |
| B1 | c10 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3; the acceptance (c10) | pass | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case. Every limit is exact (equality of bits
or of messages), so the margins are 1.

Beside these, by rule 7: before the registered run `python scripts/fmt_check.py rcfd-io rcfd-api` and
`cargo clippy -p rcfd-io -p rcfd-api --all-targets -- -D warnings`; after it `cargo test -p rcfd-cli --release --test
docs_site`, `python scripts/roadmap_proposals.py check --start 1127 docs/roadmap/proposals/0944-F-1087.json` and
`python scripts/process_report.py --check`. Each is made once.

**Defaults (rule 3).** No golden, schema, CLI help, tools list, case hash table or `baseline_hashes.rs` is touched; no
additive golden edit is needed. The changed shared files are `crates/rcfd-api/src/sim.rs` (the file branch of
`build_untransformed_mesh` only) and `crates/rcfd-api/src/solid_case.rs` (the file branch of `mesh` only); a case that
does not name a `.rcfdmesh` or a file starting with `RCFDCASE` takes exactly today's code. H1, DE and B1 check it.

## Negative controls and mutations (rule 16)

F1, F2 and N1 are the negative controls. Planned mutations, each run once on a `git archive` copy of the code commit in
the scratch folder with `--target-dir target/mutation`, `git diff --stat` checked before each:

| Id | Mutation | Expected to be caught by |
|---|---|---|
| M1 | solid node coordinates written through `f32` | R2 (fan blade), R3 |
| M2 | the major-version test removed from D5 (any major read) | F1 |
| M3 | the magic branch of `build_untransformed_mesh` removed | R1 (b) |
| M4 | the `rcfdmesh` branch of the solid case removed | R3 |
| M5 | surface-set faces written with face index 0 | R2 |
| M6 | D5's frame walk skipped (the container's own "truncated file" message, without path or byte) | F1 (c) |
| M7 | `mesh_differences` ignores patch rotations | N1 |

M2 is committed as `crates/rcfd-api/tests/native_mesh_f1087.mutation.patch`, first line
`# expect-fail: cargo test -p rcfd-api --release --test native_mesh_f1087 -- f1_newer_major_and_truncated_files_are_refused_with_a_location`.

## Decision rule

Done for F-1087 if every clause holds in its registered run with no amendment (R1 to R4, F1, F2, H1, N1, DE, B1 all
met), the defaults are bit-identical (H1, DE, B1) and each mutation M1 to M7 is caught by a registered check; partial
otherwise. A mutation that does not compile is not a run and is reported as such; it makes the item partial.

## Not covered

The tool that writes these files (`build_mesh`, F-1088) and which build records which provided structure (the family
items). Block properties and shell orientation references of a solid mesh (refused at write in format 1; the solid case
sets them from its own tables). A rebuild of `AmrMesh` or a layering run from the stored records (the records are checked
equal to what was stored, not used). The Studio, the MCP server and the CLI (no command reads or writes the file yet).

## Open questions for the maintainer

1. **Generators with no valid mesh at their schema defaults.** `annulus_3d_sector`, `annulus_3d_cylindrical_interface`
   and `annulus_3d_sector_cylindrical_interface` refuse at their defaults (`sector_angle = 0`, `r_interface = 0`). (a)
   Check the refusal at the defaults and round-trip the mesh of the text an existing test builds (recommended; registered
   above); (b) give the two keys defaults that build, which changes the schema golden and the default behaviour; (c) leave
   the three out. Taken (a) on the maintainer's standing instruction of 2026-11-11 (take the recommendation): it adds an
   input and changes no default, golden or scope.

## Addendum 1: results (2026-11-30)

Commits: registration 4b4e58b2; code, tests and the topic paragraph e180fa20; the committed mutation 0a344e0d. Each
registered run was made once, in the worktree, with `CARGO_TARGET_DIR` the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`, on e180fa20 (the test file and the code are unchanged by 0a344e0d, which adds only the patch).

Before the run, by rule 7: `python scripts/fmt_check.py rcfd-io rcfd-api` found formatting differences in the three new or
changed files of this work only (`native_mesh.rs`, the module line of `crates/rcfd-io/src/lib.rs`, the test file); they
were formatted with `rustfmt` before the code commit, and the check was run a second time only to list those files.
`cargo clippy -p rcfd-io -p rcfd-api --all-targets -- -D warnings`: clean.

| Id | Measured | Met |
|---|---|---|
| R1 | 16 generators in `case_schema()`; the three of question 1 refused at their schema defaults (`r_interface = 0 must lie strictly between r_in = 0.5 and r_out = 10`; `needs 0 < sector_angle < 180 degrees (got 0)`; `needs 0 < sector_angle < 360 degrees (got 0)`); all 16 meshes (352 to 138192 cells, the fan passage 27973283 bytes) read back with 0 differences, built through the flow case's `mesh.file` with 0 differences, bytes equal on rewrite | met, 16 of 16 |
| R2 | hex8 (45 nodes, 16 elements), tet4 (45, 96), tet10 (225, 96), fan blade (1921, 1056): 0 differences, `==` true, 10 nodes per Tet10, bytes equal on rewrite | met, 4 of 4 |
| R3 | model meshes of the generator and file cases: 0 differences; 6075 displacement values, bits equal | met |
| R4 | the file with every part (694202 bytes) and the five files with one structure each: 0 differences, bytes equal on rewrite, no unknown sections | met, 6 of 6 |
| F1 | (a) refused by the reader, the flow case (at `mesh.file`) and the solid case (at `mesh.file`), each "<path>: section 'meta': rcfd-mesh major version 2 is newer than this build reads (1)"; (b) "<path>: byte 8: container version 2 is not read by this build (it reads 1 to 1)"; (c) 3224 of 3224 proper prefixes refused with the path, `truncated` and `byte <k>`, none panicked; (d) "<path>: section 'solid': truncated: 8 bytes needed at byte 1016 of 1016" | met |
| F2 | case container: "section 'meta': the container holds format 'rcfd-case', not 'rcfd-mesh'"; no `fv/mesh` in a flow case and no `solid` in a solid case refused at `mesh.file`; `meshes/x.vtk` kept "'meshes/x.vtk': only Gmsh .msh files are read"; at write, "block 0: a block property is not stored by format 1", "node set 'bad': member 882 is out of range", "neither a finite-volume mesh nor a solid mesh" | met, 7 of 7 |
| H1 | 12 of 12 samples without the magic, `content_hash` equal to ADR 0936's table DH | met |
| N1 | identical copies give no differences; 6 of 6 changes seen (coordinate: points, derived geometry and hash; patch kind; rotation angle; mid-edge nodes; surface face; solid node) | met |
| DE | `rcfd-io` `--lib` 32 passed; `rcfd-api` `--lib` 160 passed (4 ignored before this work); `gmsh_samples` 1 passed; `sb_solid_case` 8 passed (4 ignored before this work); `case_hashes_w48u` 1 passed; `w48v_case_hashes` 0 passed, its one test ignored before this work; 0 failed | met |
| B1 | `baseline_hashes` 3 passed, 0 failed (1 ignored before this work) | met |

**Mutations**, on a `git archive` copy of e180fa20 made a git repository of its own, `--target-dir target/mutation`;
`git diff --stat` showed one file and one line before each mutant; each compiled and was reverted to a clean tree:

| Id | Caught by |
|---|---|
| M1 | R2 (all four meshes: "nodes: first difference at coordinate 0") and R3 (the case's node-set boxes select no node) |
| M2 | F1 (the reader and the flow case accepted the file; the solid case did not refuse at `mesh.file`) |
| M3 | R1 (b) (the flow case sent the file to the Gmsh reader: "gmsh: unexpected token 'RCFDCASE...'") |
| M4 | R3 (the solid case refused the file as not `.msh`) |
| M5 | R2 (all four: "surface sets differ") |
| M6 | F1 (b) and (c) (the container's own messages, without the byte: 0 of 3224 prefixes) |
| M7 | N1 (the rotation angle row: no difference) |

Seven of seven caught. M2 is the committed patch `crates/rcfd-api/tests/native_mesh_f1087.mutation.patch`; `git apply
--check` passes for it.

**Deviations.** N1's row "two mid-edge nodes of one Tet10 swapped" was made as an exchange of the numbers of the two
mid-edge nodes (local 4 and 5 of element 0: coordinates, connectivity and node sets exchanged, so the mesh is the same
geometry under another numbering), not as a swap inside that element's connectivity alone. That second reading cannot be
built: `SolidMesh::add_block` refuses it, since with the mid-edge nodes of edges (0, 1) and (1, 2) exchanged the Jacobian
at local node 1 of an affine tetrahedron becomes `det[e1 - 2 e2, -3 e2, e3 - 2 e2] = -3 det[e1, e2, e3]` (`e_i` its edge
vectors from node 0), worked out while writing the test and before its run. The limit and the expected result (a
difference named "connectivity") are unchanged. No limit was changed, no registered run was repeated, and no test was
ignored.

**After this addendum was written**, each once: `cargo test -p rcfd-cli --release --test docs_site` 2 passed; `python scripts/roadmap_proposals.py check --start 1127 docs/roadmap/proposals/0944-F-1087.json` gave "F-1087: todo -> done; note + 632 characters"; `python scripts/process_report.py --check` gave one failure, the generated `docs/adr/index.md` not current (left to the lead, rule 9). This paragraph was added after those runs and holds no link.

**Not run.** Nothing registered was left out.

**Size (actual):** done; 0; 0; 1; 170000.

**Decision by the registered rule: done.** Every clause held in its registered run with no amendment (R1 to R4, F1, F2,
H1, N1, DE, B1 met), the defaults are bit-identical (H1, DE, B1, no golden or table touched) and each of the seven
mutations was caught. The reading of N1's swap above is stated for the lead.

### Open questions for the maintainer

Question 1 above was taken at (a) on the standing instruction; none is left open.

### For the lead: roadmap entries

> Status of F-1087: done.

> ADR 0944, 2026-11-30, done: a native mesh file .rcfdmesh in the F-015 container (format rcfd-mesh 1) holds the finite-volume mesh by mesh_to_bytes, its node sets, an rcfd_fem solid mesh with typed blocks and sets, the provided structures (lattice, layer stack, interface blocks, recipe counts) and the recipe; flow cases read it by its magic and solid cases by its extension; all 16 generators, the solid boxes and the fan blade round-trip with 0 differences in every bit, newer major versions and every truncated prefix are refused with the path and byte or section, the 12 Gmsh samples keep their hashes; 7 of 7 mutations caught.

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): no open question; N1's reading (a renumbering of the two mid-edge nodes, since the literal swap inverts the element) is accepted.

Merged at 60a56f43.
