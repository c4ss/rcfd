# ADR 0936: F-1025 registration: Gmsh $Periodic sections read into translational and rotational periodic pairs

Status: **REGISTERED 2026-11-30, written before any code of F-1025 and before any run of its checks.** Before this text
nothing of F-1025 was written in the repository: the files under "What was read" were read, the Gmsh 4.15.2 Python wheel
wrote two exploratory files in the scratch folder (to see the layout it writes, below), and the existing library at the
brief's commit was run once on the twelve existing samples to record the hashes of D-hash below. Results go in the addenda
at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1025-gmsh-periodic-import.md` ([the brief](briefs/f1025-gmsh-periodic-import.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1025-gmsh-periodic-import`, at
the brief's commit e2943556 (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f1025-gmsh-periodic-import-scratch`. Parent: the scoping
[ADR 0932](0932-scoping-proposal-named-mesh-regions-and-region-setup-from-the-mcp-server.md) (key `gmsh-periodic-import`).

Size (agent): done; 0; 0; 1; 120000

## The item

The acceptance of F-1025 (read from `docs/roadmap.json` by a script), unchanged:

> The Gmsh reader reads $Periodic of MSH 2.2 and 4.1, ASCII and binary, and makes each entity pair whose node map covers two named patches a periodic pair through Mesh::set_periodic or set_periodic_rotation, axis, origin and angle recovered from the affine matrix and checked against the node map; a pair it cannot map (a partial patch, a transform neither a translation nor a rotation, an unnamed entity) is listed in the reader's notes and left unpaired, never dropped silently; on a rotational sector sample and a translational channel sample the matched face centres agree after the transform to 1e-12 relative; every existing Gmsh sample without $Periodic reads to the same Mesh::content_hash as before; the section layout comes from the Gmsh reference manual's file-format chapter, read and located in the registration. Every limit not stated here is registered in the ADR before the run; every new key is optional, a case without it keeps its bits and its case hash, and generator meshes give identical results.

Clauses: **c1** $Periodic of MSH 2.2 and 4.1, ASCII and binary, read; **c2** each entity pair whose node map covers two
named patches made a pair through `set_periodic` or `set_periodic_rotation`; **c3** axis, origin and angle recovered from
the affine matrix and checked against the node map; **c4** an unmappable pair (partial patch, transform neither a
translation nor a rotation, unnamed entity) listed in the reader's notes and left unpaired; **c5** on a rotational sector
sample and a translational channel sample the matched face centres agree after the transform to 1e-12 relative; **c6**
every existing Gmsh sample without $Periodic reads to the same `Mesh::content_hash`; **c7** the layout from the Gmsh
reference manual, read and located; **c8** every limit registered here; new keys optional, cases keep their bits and case
hash, generator meshes identical.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full; ADR 0932 in full; the F-1025 and F-107 entries of
`docs/roadmap.json` (by a script); `crates/rcfd-io/src/gmsh.rs` in full (814 lines: `Reader` lines 19 to 114, the section
loop of `read_bytes` lines 183 to 257 with the skip of unknown sections at line 249, `read_entities` 259 to 291,
`read_elements_v2` 338 to 390, `group_names` 424 to 441, `assemble` 443 to 507, the unit tests 509 to 814);
`crates/rcfd-io/src/common.rs` lines 1 to 264 (`build_mesh`, `guess_kind`); `crates/rcfd-io/src/lib.rs` in full
(`read_msh_with_notes`, whose Gmsh branch returns no notes, line 52); `crates/rcfd-mesh/src/mesh.rs` lines 20 to 120
(`Patch`, `PeriodicRotation`, `matrix`, `apply_point`, `inverse`) and 660 to 760 (`set_periodic`, `set_periodic_rotation`,
`content_hash`, which hashes points, faces, owners, patch names, starts and sizes and zones, not patch kinds or periodic
partners); `crates/rcfd-fv/src/geometry.rs` lines 140 to 300 (the solver's geometric `periodic_map`: a translation pair is
matched by the shift of the patches' mean face centres, a rotation pair by the patch's `PeriodicRotation`);
`crates/rcfd-mesh/src/gen.rs` lines 305 to 316 (a translational pair is set from both sides); the callers of the reader
(`crates/rcfd-api/src/sim.rs:706`, `crates/rcfd-cli/src/main.rs:818`, `crates/rcfd-workspace/src/meshes.rs:409`);
`crates/rcfd-io/tests/gmsh_samples.rs` lines 1 to 60 and `scripts/gen_gmsh_samples.py`; the
[tolerance table](../process/tolerances.md); ADR 0930 for the form; the registration lint of `scripts/process_report.py`
(`checks_table`, `sec_r`). A search of the repository for `$Periodic` in `.msh`, `.rs`, `.py` and `.md` files found it in
no sample and no code, only in ADR 0932, the brief and `docs/ROADMAP.md`: no existing sample or case carries the section.

### The Gmsh reference manual (c7)

Read in this conversation: the Gmsh reference manual, HTML edition at `https://gmsh.info/doc/texinfo/gmsh.html` (fetched
2026-11-30, saved in the scratch folder as `manual/msh_format.html`), the documentation of the open-source Gmsh project.
Located:

- **Chapter 10 "Gmsh file formats", section 10.1 "MSH file format"** (format 4.1): the section list names "the
  periodicity relations ($Periodic)"; the layout is
  `$Periodic numPeriodicLinks(size_t)`, then per link `entityDim(int) entityTag(int) entityTagMaster(int)`,
  `numAffine(size_t) value(double) ...`, `numCorrespondingNodes(size_t)` and pairs `nodeTag(size_t)
  nodeTagMaster(size_t)`, then `$EndPeriodic`. The binary rule of the same section: "all the numerical values (integer and
  floating point) not marked as ASCII in the format description below are written in binary form, using the type given
  between parentheses". The list of changes from 4.0 to 4.1 in the same section: "The $Periodic section has been changed
  to always provide the number of values in the affine transform (which can be zero, if the transform is not provided)."
- **Section 10.3.1 "MSH file format version 2 (Legacy)"**: `$Periodic number-of-periodic-entities`, per entity
  `dimension entity-tag master-entity-tag`, an optional `Affine value ...`, `number-of-nodes`, pairs
  `node-number master-node-number`, `$EndPeriodic`. Its binary paragraph lists the binary forms of `$Nodes` and
  `$Elements` and says "All other sections are identical to ASCII, except that node-number, elm-number,
  number-of-nodes-per-element and values are written in binary format. Beware that all the $End tags must start on a new
  line." That sentence does not say whether the integers of `$Periodic` are binary.
- **The matrix and its direction**: chapter 6 (the `.geo` language, mesh commands), the command
  `Periodic Curve | Surface { ... } = { ... } Affine | Translate { ... }`: "Affine takes a 4 x 4 affine transformation
  matrix given by row"; the API entry `gmsh/model/mesh/setPeriodic` (chapter 7): "Set the meshes of the entities of
  dimension dim and tag tags as periodic copies of the meshes of entities tagsMaster, using the affine transformation
  specified in affineTransformation (16 entries of a 4x4 matrix, by row)"; and tutorial t18 (section 2.18):
  "Periodic Surface {2} = {1} Translate {1, 0, 0};" with "surface 2 (the right side of the cube) should match the mesh from
  surface 1 (the left side)". So the matrix `A`, 16 values by row, maps a master point to its slave point:
  `x_slave = A x_master` in homogeneous coordinates.

### What Gmsh 4.15.2 writes (scratch exploration)

The Python wheel of Gmsh 4.15.2 (the version `scripts/gen_gmsh_samples.py` used for the existing samples) meshed a box
with `setPeriodic(2, [x=2 face], [x=0 face], translation by 2 in x)` and a 30-degree annular sector with a rotation about
z, each written in the four flavours (files `explore/ch_*.msh` and `explore/sec_*.msh` of the scratch folder). Seen:

- MSH 4.1 ASCII and binary: nine links (four points, four curves, one surface), each with `numAffine` 16; the binary
  section is laid out as the manual's types say (size_t count, three int, size_t 16, 16 doubles, size_t count, size_t
  pairs).
- MSH 2.2 ASCII **and binary**: one link (the surface), `Affine` followed by the 16 values on the same line; in the binary
  file the whole `$Periodic` section is ASCII text. This settles the ambiguity of section 10.3.1 for the files Gmsh writes.
- The surface link's node map holds every node of the surface, its boundary curves' and points' nodes included (44 nodes
  for the 5 by 5 grid of the box face here, 58 for the sector face).

## Design

**D1. Reading.** A `$Periodic` section is parsed by the layout above: for version 4.x the typed layout of 10.1 (binary
by the declared types, `int` 4 bytes, `size_t` 8, `double` 8, the endianness of the file's marker); for version 2.x ASCII
tokens in both ASCII and binary files (what Gmsh writes, above), with `Affine` and the values to the end of its line
optional. Links of dimension 0, 1 and 3 are read and not used for pairing: one note gives their count. A section that
cannot be parsed (a token of the wrong kind, a truncated binary block) does not fail the read: the reader skips to
`$EndPeriodic` as it does today, makes no pair, and adds the note "$Periodic section not read: <reason>". A file without
the section takes exactly today's path: no new code runs on it and its notes stay empty.

**D2. Names.** A surface entity's patch name is the name its surface elements get today (`group_names`, dimension 2):
from `$Entities` for 4.1, from the elements' tags for 2.x. An entity is unmappable, noted and unpaired, when it has no
physical group (its name would be the fallback `entity_2_<tag>`; this is the acceptance's "unnamed entity"), when it is in
more than one physical group, when it has no surface element in the file, or when its name is not a boundary patch of the
built mesh.

**D3. Grouping.** Surface links are grouped by (slave patch, master patch). A group is unmappable when slave and master
are the same patch, when one patch is in two groups, or when the links of a group carry different matrices (entries
differ by more than `eps`, D4).

**D4. The transform.** `A` must have 16 values (`numAffine` 0, an absent `Affine`, or another count: noted, "no affine
transform"). With `L` its upper-left 3 by 3 block, `t` its last column's first three entries, `eps = 1e-8` and `L_ref` the
diagonal of the mesh's bounding box, the bottom row must be `[0, 0, 0, 1]` within `eps`, and then:

- **translation** when `max |L - I| <= eps`: offset `t`; made by `set_periodic(slave, master)` and
  `set_periodic(master, slave)`, as the generators do.
- **rotation** when `max |L^T L - I| <= eps` and `det L > 0` and not a translation. From Rodrigues' form
  `L = c I + s [a]_x + (1 - c) a a^T` (the formula of `PeriodicRotation::matrix`, `mesh.rs` lines 61 to 83): the skew part
  gives `s a = (L32 - L23, L13 - L31, L21 - L12) / 2` and the trace `c = (tr L - 1) / 2`, so
  `angle = atan2(|s a|, c)` in `(0, pi]` and `a = (s a) / |s a|`; where `|s a| <= 1e-6` (angle near `pi`) the axis is the
  normalised column of largest diagonal of `(L + I) / 2` and the angle `pi`. The map is `x -> o + L (x - o)`, so
  `t = (I - L) o`; a component of `t` along `a` (`|t . a| > eps L_ref`) is a screw motion, noted and unpaired. For `o`
  perpendicular to `a`, with `u = a x o`: `t = (1 - c) o - s u` and `a x t = (1 - c) u + s o`, so
  `t + cot(angle/2) (a x t) = 2 o` (using `s / (1 - c) = cot(angle/2)` and `(1 - c)^2 + s^2 = 2 (1 - c)`), that is
  `o = (t + cot(angle/2) (a x t)) / 2`, the point of the axis nearest the coordinate origin. Made by
  `set_periodic_rotation(master, slave, o, a, angle)`: the method's contract is "`b` is `a` rotated by `angle`", and the
  slave is the master's image (the matrix's direction, above).
- otherwise (a scaling, shear, reflection or a general affine map): noted "neither a translation nor a rotation",
  unpaired.

`eps = 1e-8` is the tolerance table's row "Same discrete problem by two routes" (relative difference `<= 1e-8`): the
file's matrix and the node coordinates are two routes to the same map.

**D5. Checked against the node map (c3).** For every node pair of a group, both `|A x_m - x_s|` and the distance between
the recovered map's image of `x_m` (`PeriodicRotation::apply_point` with `o`, `a`, `angle`, or `x_m + t`) and `x_s` must be
at most `eps L_ref`; a node tag the file does not define is a failure. On failure the group is noted with the worst
distance and the node, and left unpaired.

**D6. Coverage (c2, c4).** The group's node map must carry every face of the slave patch onto a face of the master patch:
for each slave face, the set of its points mapped through the node map is the point set of a master face, each master
face is hit once, and the two patches have equal face counts. Otherwise the group is noted as partial with the count of
faces mapped, and left unpaired. The matched face pairs are kept for D7 and for check F1.

**D7. Notes and report.** New functions `gmsh::read_bytes_with_report` and `gmsh::read_file_with_report` return the mesh
and a `GmshReport` with `notes` (strings) and `periodic` (one entry per pair made: slave, master, the transform as a
translation offset or a rotation's origin, axis and angle, the matched face pairs). Every pair made is also a note
("periodic pair made: ..."), every unmappable group a note with its reason. `read_bytes` and `read_file` keep their
signatures and return the same mesh; `read_msh_with_notes` passes the Gmsh notes on, so the CLI and the workspace show
them; for a file without the section they are empty, as today. No case key is added: pairing a mesh file from a case is
F-1029's (`mesh.periodic_pairs`).

**D8. Samples.** Two meshes written by the Gmsh 4.15.2 wheel in the four flavours, from a script committed beside them
(`crates/rcfd-io/tests/data/gen_gmsh_periodic_samples.py`), fixed now:

- **channel**: the box `[0,2] x [0,1] x [0,1]`, transfinite hexahedra 4 by 2 by 2, physical surfaces `left` (x = 0,
  master), `right` (x = 2, slave), `walls` (the rest), volume `fluid`; `setPeriodic` right from left with the
  translation `(2, 0, 0)`. Files `periodic_channel_v{2.2,4.1}_{ascii,bin}.msh`.
- **sector**: the annular sector `1 <= r <= 2`, `0 <= z <= 1`, 30 degrees, about the axis through `(0.3, -0.2, 0)` along
  `+z`, tetrahedra with `Mesh.MeshSizeMax = 0.4`; physical surfaces `side_a` (the start face, master), `side_b` (the end
  face, slave), `walls`, volume `fluid`; `setPeriodic` side_b from side_a with the rotation by `+30` degrees about that
  axis, given as the 16-entry matrix. Files `periodic_sector_v{2.2,4.1}_{ascii,bin}.msh`.

The negative controls use the reader's in-file two-hexahedron fixture (`gmsh.rs` tests), extended with a `$Periodic`
section in each of its five flavours.

## Checks

The registered run, once each, in the worktree with `CARGO_TARGET_DIR` the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`:

1. `cargo test -p rcfd-io --release --test gmsh_periodic_f1025 -- --test-threads=1 --nocapture` (P1, P2, F1, H1, DH),
2. `cargo test -p rcfd-io --release --lib` (T1, FX, N1 to N6, and the existing unit tests),
3. `cargo test -p rcfd-io --release --test gmsh_samples --test interchange --test w27c_registry` and
   `cargo test -p rcfd-workspace --release --test mesh_f272` (DE),
4. `cargo test -p rcfd-api --release --test baseline_hashes` (B1).

`L_ref` is the diagonal of the mesh's bounding box. Estimates come from the rounding of 16-digit values (ASCII files
print 16 significant digits; a rotation of unit-size coordinates in double precision errs by a few `1e-16`).

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| P1 | c1, c2 | channel, all four flavours: exactly one pair made, `right` and `left` both `PatchKind::Cyclic`, each the other's `periodic_with`, `rotation` `None`; the report's offset against `(2, 0, 0)`, max abs difference over `L_ref` (`p1_translational_channel_all_flavours`) | pair made 4 of 4; `<= 1e-12` | the acceptance (c1, c2); the tolerance table, row "Same discrete problem by two routes", `1e-12` where only rounding separates | 4 of 4; `1e-16` | 1; 1e4 | code verification |
| P2 | c1, c2, c3 | sector, all four flavours: exactly one pair, both `Cyclic`, `side_a`'s rotation maps it onto `side_b`; `abs(angle - pi/6)`; `1 - a . e_z`; the distance of the recovered `o` from the line through `(0.3, -0.2, 0)` along `e_z` over `L_ref` (`p2_rotational_sector_all_flavours`) | pair made 4 of 4; each `<= 1e-12` | the acceptance; the tolerance table, row "Same discrete problem by two routes" (`1e-12`, rounding only) | 4 of 4; `5e-16`; `1e-16`; `5e-16` | 1; 2e3; 1e4; 2e3 | code verification |
| F1 | c5 | both samples, all four flavours: over the matched face pairs of the report, `max abs(T(c_master) - c_slave) / L_ref`, `T` the mesh's stored rotation of the master patch (sector) or the report's offset (channel), `c` the mesh's face centres (`f1_matched_face_centres_after_the_transform`) | `<= 1e-12`, 8 of 8 | the acceptance (c5) | `1e-15` | 1e3 | code verification |
| T1 | c3 | recovery of D4 on matrices built by `PeriodicRotation::matrix` and `t = (I - L) o`: angles 30, 90, 179 and 180 degrees, axes `e_z`, `(1, 2, 3)/norm`, `(-1, 0.5, 0.2)/norm`, origins perpendicular to the axis; `max(abs(angle error), 1 - a . a_true, abs(o - o_true)/(1 + abs(o_true)))`; and a pure translation (`t1_affine_recovery_closed_form`) | `<= 1e-12` | the tolerance table, row "Agreement with a closed form" (`<= 1e-9` where exact for the discrete problem) and row "Same discrete problem by two routes" (`1e-12`, rounding only); the tighter is registered | `1e-15` | 1e3 | code verification |
| FX | c1 | the two-hexahedron fixture with `$Periodic` linking inlet (master) to outlet (slave) by the translation `(2, 0, 0)` in its five flavours (2.2 ASCII, 2.2 binary little- and big-endian, 4.1 ASCII, 4.1 binary): one pair made in each, and the content hash of each equal to the fixture without the section (`fx_fixture_periodic_all_flavours`) | 5 of 5 | the acceptance (c1) | 5 of 5 | 1 | code verification |
| N1 | c4 | fixture, the node map missing the pairs of two nodes of the slave face: no `Cyclic` patch, a note naming "partial", content hash equal (`n1_partial_patch_noted`) | as stated | the acceptance (c4, "a partial patch") | as stated | 1 | code verification |
| N2 | c4 | fixture, a matrix with a shear entry `L12 = 0.5`: no pair, a note naming "neither a translation nor a rotation" (`n2_shear_noted`) | as stated | the acceptance (c4) | as stated | 1 | code verification |
| N3 | c4 | fixture, the linked entities without a physical group: no pair, a note naming "no physical group" (`n3_unnamed_entity_noted`) | as stated | the acceptance (c4, "an unnamed entity") | as stated | 1 | code verification |
| N4 | c3, c4 | fixture, the matrix a translation by `(3, 0, 0)` while the node map pairs the faces at x = 0 and x = 2: no pair, a note naming "node map" and the worst distance (`n4_node_map_disagrees_noted`) | as stated | the acceptance (c3, "checked against the node map") | as stated | 1 | code verification |
| N5 | c4 | fixture, master and slave entities in one physical group: no pair, a note naming "same patch" (`n5_both_sides_in_one_patch_noted`) | as stated | the acceptance (c2, "two named patches") | as stated | 1 | code verification |
| N6 | c4 | fixture, a 4.1 binary `$Periodic` truncated inside a link: the mesh reads, no pair, a note naming "$Periodic section not read", content hash equal (`n6_unreadable_section_noted`) | as stated | the acceptance (c4, "never dropped silently"); rule 3 (a file that read before still reads) | as stated | 1 | code verification |
| H1 | c6, c8 | each of the eight periodic samples read with its `$Periodic` section cut out of the bytes gives no notes and the same `content_hash` as the sample read with it (`h1_pairing_changes_no_content_hash`) | equal, 8 of 8 | the tolerance table, row "Bit-identity of default output" | equal | 1 | unchanged default output |
| DH | c6, c8 | the twelve existing samples of `crates/rcfd-io/tests/data` read through `read_msh_with_notes`: `content_hash`, FNV-64 of the `Debug` text of `patches()`, and the number of notes, against the values recorded on the library at e2943556 (table below) (`dh_existing_samples_keep_their_hashes`) | equal, 12 of 12; notes 0 | the acceptance (c6); the tolerance table, row "Bit-identity of default output" | equal | 1 | unchanged default output |
| DE | c6, c8 | the existing tests unedited and passing: `rcfd-io` `--lib`, `gmsh_samples`, `interchange`, `w27c_registry`; `rcfd-workspace` `mesh_f272` | 0 failed | rule 3 | 0 failed | 1 | unchanged default output |
| B1 | c8 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3; the acceptance (generator meshes identical) | pass | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case. The wide margins of P1, P2, F1 and T1
are those of checks where only rounding separates two routes; the limits are the acceptance's and the table's, not
chosen from the estimate.

The values of DH, recorded by `cargo run -p rcfd-io --release --example f1025_base_hashes` on a `git archive` copy of
e2943556 in the scratch folder (an example file added to that copy only; nothing in the worktree), each with 0 notes:

| Sample | `content_hash` | patches hash |
|---|---|---|
| `hex_v2.2_ascii.msh`, `hex_v2.2_bin.msh`, `hex_v4.1_ascii.msh`, `hex_v4.1_bin.msh` | `81176da887c0f68b` | `0c54c783a0ca0fe6` |
| `prism_v2.2_ascii.msh` | `f80cd848558bcb28` | `a5f4753e8c0a0231` |
| `prism_v2.2_bin.msh` | `a61cba20501e8730` | `a5f4753e8c0a0231` |
| `prism_v4.1_ascii.msh` | `12317bed4ee51228` | `a5f4753e8c0a0231` |
| `prism_v4.1_bin.msh` | `3892e75780aed1b0` | `a5f4753e8c0a0231` |
| `tet_v2.2_ascii.msh`, `tet_v4.1_ascii.msh` | `72fc8c9088b711d0` | `03c23efbc13908e5` |
| `tet_v2.2_bin.msh`, `tet_v4.1_bin.msh` | `9bfac88b3f38db21` | `03c23efbc13908e5` |

Beside these, by rule 7, before the registered run: `python scripts/fmt_check.py rcfd-io` and
`cargo clippy -p rcfd-io --release --all-targets -- -D warnings`; after it: `cargo test -p rcfd-cli --release --test
docs_site`, `python scripts/roadmap_proposals.py check docs/roadmap/proposals/0936-F-1025.json` and
`python scripts/process_report.py --check`. Each is made once.

**Defaults (rule 3).** No golden, schema, case hash table or `baseline_hashes.rs` is touched; no shared solver file
changes (only `crates/rcfd-io/src/gmsh.rs`, one line of `crates/rcfd-io/src/lib.rs` for the notes, new test files and
samples). `baseline_hashes` is run because the brief's goal lists it. No additive golden edit is needed.

## Negative controls and mutations (rule 16)

N1 to N6 are the negative controls. Planned mutations, each run once on a `git archive` copy of the code commit in the
scratch folder with `--target-dir target/mutation`, `git diff --stat` checked before each:

| Id | Mutation | Expected to be caught by |
|---|---|---|
| M1 | the origin of D4 with `a x t` negated: `o = (t - cot(angle/2) (a x t)) / 2` | P2, F1, T1 |
| M2 | the rotation made from the slave: `set_periodic_rotation(slave, master, ...)` | P2, F1 |
| M3 | D5's node-map check always passes | N4 |
| M4 | D6's coverage check always passes | N1 |
| M5 | D2's "no physical group" refusal removed | N3 |
| M6 | the 2.x reader ignores the `Affine` line (no matrix) | P1, P2, F1, FX (2.2 flavours) |
| M7 | 4.1 binary `numAffine` read as a 4-byte `int` | P1, P2, F1, FX (4.1 binary), or N6's note |

M1 is committed as `crates/rcfd-io/tests/gmsh_periodic_f1025.mutation.patch`, first line
`# expect-fail: cargo test -p rcfd-io --release --test gmsh_periodic_f1025 -- f1_matched_face_centres_after_the_transform`.

## Decision rule

Done for F-1025 if every clause holds in its registered run with no amendment (P1, P2, F1, T1, FX, N1 to N6, H1, DH, DE,
B1 all met), the defaults are bit-identical (DH, H1, DE, B1) and each mutation M1 to M7 is caught by a registered check;
partial otherwise. A mutation that does not compile is not a run and is reported as such; it makes the item partial.

## Not covered

A solver run on an imported periodic mesh (the solver's own `periodic_map` matches the pair geometrically; using a pair
from a case is F-1029, `mesh.periodic_pairs`). Periodic links between curves or points (2D meshes are not read). A
physical group that holds both sides of a link (noted, N5; see question 1). Gmsh's `$Periodic` of format 4.0, which the
reader refuses as today. The OpenFOAM writer's storing of a rotation (F-107's caveat).

## Open questions for the maintainer

1. **Both sides of a link in one physical group** (a common way to tag "periodic" in a `.geo` file). (a) Note it and leave
   it unpaired, as the acceptance's "two named patches" reads (recommended; implemented); (b) split the patch into two in
   the reader by entity, which changes the patch layout and so the content hash of such files, and belongs with F-1027's
   patch splits. This widens the scope, so it is listed and not taken.
2. **Where the translation offset lives.** `Patch` stores a rotation but no translation; the solver recovers the offset
   from the mean face centres. (a) Keep it so, the report carries the offset (recommended); (b) add an offset to `Patch`,
   which touches `rcfd-mesh`'s serialised type. Taken (a), on the maintainer's standing instruction of 2026-11-11 (take the
   recommendation).

## Amendment 1 (2026-11-30): a defective channel sample, and its corrected checks

Written after the registered run of step 1 (`gmsh_periodic_f1025`, at a460c488) and before any code or run this amendment
covers. Nothing above is changed.

**What the run gave.** P2, H1 and DH met; F1's four sector rows met (largest `4.15e-16`); **P1 missed** (pair made 0 of
4; its offset rows did not run) and **F1's four channel rows missed** (no pair to check). The reader's note on each channel
file: "periodic link of 'right' to 'left' not paired: a partial patch: the node map carries 0 of the 4 faces of 'right'
onto the 4 faces of 'left'".

**Diagnosis.** The four hex channel samples carry a surface link with no node pairs: in `periodic_channel_v2.2_ascii.msh`
the section is `1`, `2 2 1`, `Affine 1 0 0 2 0 1 0 0 0 0 1 0 0 0 0 1`, `0`. Gmsh 4.15.2 wrote no node correspondence for
these transfinite surfaces, although `setPeriodic` was set before meshing (seen in the file; the cause inside Gmsh was not
investigated). The reader did what D6 registers: the node map covers none of the patch, so the link is noted as partial and
left unpaired. The fault is in the set-up of P1 and of F1's channel half (a sample without a node map), not in the reader.
The scratch exploration's channel, meshed with unstructured tetrahedra (`explore/ch_*.msh`, before the registration),
carried 44 node pairs per surface link.

**Records (rule 2).** `p1_translational_channel_all_flavours` and `f1_matched_face_centres_after_the_transform` become the
ignored records `p1_translational_channel_all_flavours_known_miss` and
`f1_matched_face_centres_after_the_transform_known_miss`, bodies and limits unchanged, the ignore naming this amendment.
The four hex channel samples stay as their inputs. They are not run again.

**Correction.** A second channel sample, `periodic_channel_tet_v{2.2,4.1}_{ascii,bin}.msh`: the same box, the same physical
groups (`left` master, `right` slave, `walls`, `fluid`) and the same `setPeriodic` translation `(2, 0, 0)`, meshed with
unstructured tetrahedra at `Mesh.MeshSizeMax = 0.5`, written by a function added to `gen_gmsh_periodic_samples.py` (the hex
and sector functions unchanged). New checks in `gmsh_periodic_f1025.rs`, run once:

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| P1b | c1, c2 | P1's check on the tet channel, all four flavours (`p1b_translational_tet_channel_all_flavours`) | pair made 4 of 4; `<= 1e-12` | as P1 | 4 of 4; `1e-16` | 1; 1e4 | code verification |
| F1b | c5 | F1's check on the tet channel, all four flavours (`f1b_matched_face_centres_tet_channel`) | `<= 1e-12`, 4 of 4 | the acceptance (c5) | `1e-16` | 1e4 | code verification |
| H1b | c6, c8 | H1's check on the tet channel, all four flavours (`h1b_tet_channel_pairing_changes_no_content_hash`) | equal, 4 of 4 | as H1 | equal | 1 | unchanged default output |

The registered run of this amendment: `cargo test -p rcfd-io --release --test gmsh_periodic_f1025 -- p1b_ f1b_ h1b_
--test-threads=1 --nocapture`.

**The committed mutation.** F1 is now an ignored record, so the patch's first line names P2, which carries the origin row
M1 breaks: `# expect-fail: cargo test -p rcfd-io --release --test gmsh_periodic_f1025 -- p2_rotational_sector_all_flavours`.
The patch body is unchanged. In the mutation table, M1 is expected caught by P2 and T1, and M6 by P2, P1b, F1b and FX; F1
is no longer among the expected catchers.

**Decision.** By the registered rule the item is partial: a clause (c2 on the translational sample, c5 on it) needed this
amendment. This amendment does not change that rule.

**Question 3 for the maintainer: a link with an empty node map.** (a) Keep the node map required, as the acceptance reads
("whose node map covers two named patches"), and note the link (as now); (b) when a surface link's node map is empty, match
the two patches geometrically through the file's matrix, as the solver's `periodic_map` does, and note that the match was
geometric. (b) would pair Gmsh's transfinite periodic meshes, which are common for structured channels; it widens the
acceptance, so it is listed and not taken. Recommended: (b), as a follow-up item.

## Addendum 1: results (2026-11-30)

Commits: registration 929263e5; code, tests and samples a34ce04d; the committed mutation a460c488; amendment 1 e9a15098;
its code and samples 548640ca. Each registered run was made once, in the worktree, with `CARGO_TARGET_DIR` the scratch
folder's `target` and `CARGO_BUILD_JOBS=8`. Before it: `python scripts/fmt_check.py rcfd-io` (no difference) and
`cargo clippy -p rcfd-io --release --all-targets -- -D warnings` (clean), both again before amendment 1's run.

| Id | Measured | Met |
|---|---|---|
| P1 | pair made 0 of 4 (the hex channel's link has no node pairs; the reader noted "a partial patch: ... 0 of the 4 faces"); offset rows not run | **missed**, held as `p1_translational_channel_all_flavours_known_miss` (amendment 1) |
| P2 | pair made 4 of 4; `abs(angle - pi/6)` `2.22e-16` in each flavour; `1 - a . e_z` `0`; origin off the axis over `L_ref` `3.06e-17` (2.2 ASCII, 2.2 binary, 4.1 ASCII), `3.42e-17` (4.1 binary) | met |
| F1 | sector, 4 of 4, all 90 faces matched: `4.15e-16`, `3.92e-16`, `4.15e-16`, `3.52e-16`; channel, 0 of 4 (no pair to check) | sector rows met; channel rows **missed**, held as `f1_matched_face_centres_after_the_transform_known_miss` |
| T1 | worst `6.43e-16` (179 degrees about `(-1, 0.5, 0.2)`), translation `0` | met |
| FX | 5 of 5 | met |
| N1 to N6 | each: no pair, no cyclic patch, the content hash unchanged, with the notes "a partial patch: ... 0 of the 1 faces", "neither a translation nor a rotation", "entity 2 1 has no physical group (an unnamed entity)", "the node map disagrees with the transform (worst distance 1.000e0 at node 3)", "both sides are in the same patch", "$Periodic section not read: ... unexpected end of binary data" | met |
| H1 | 8 of 8 equal (channel `252287c64c01ccef` in all flavours; sector `e5a4dd6954f786cc` ASCII, `06746082b4e7bcbb` binary), no notes without the section | met |
| DH | 12 of 12 equal to the recorded `content_hash` and patches hash, 0 notes each | met |
| DE | `rcfd-io` `--lib` 32 passed; `gmsh_samples` 1, `interchange` 17, `w27c_registry` 4, `rcfd-workspace` `mesh_f272` 7 passed; 0 failed | met |
| B1 | `baseline_hashes` 3 passed, 0 failed (1 ignored before this work) | met |
| P1b | pair made 4 of 4, 66 faces each; offset error `0` | met |
| F1b | 4 of 4, all 66 faces matched, `4.53e-17` in each flavour | met |
| H1b | 4 of 4 equal (`b737425e7712e02e` ASCII, `50d965cc0eceaa4c` binary), no notes | met |

**Mutations**, on a `git archive` copy of 548640ca made a git repository of its own (`git diff --stat` showed one file
and one line before each mutant; reverted and clean after each), `--target-dir target/mutation`; each mutant compiled:

| Id | Caught by |
|---|---|
| M1 | P2 (no pair made in any flavour: the wrong origin fails D5's check) and T1 (worst `0.83`) |
| M2 | P2 (`abs(angle - pi/6)` `1.047` in each flavour) |
| M3 | N4 |
| M4 | N1 |
| M5 | N3 |
| M6 | P2, P1b and F1b (the 2.2 flavours), FX (2 of 5) |
| M7 | P2, P1b and F1b (4.1 binary), FX (4 of 5) |

Seven of seven caught. M1 is the committed patch, whose first line names P2 since amendment 1; `git apply --check`
passes for it and for all 176 committed `*.mutation.patch` files of the repository.

**Deviations.** Amendment 1 (the hex channel sample has no node map and was replaced by a tet channel; P1 and F1 are held
as known-miss records). Before the registered run, a smoke run of the reader on the scratch files `explore/*.msh` (not a
registered input) was made once, to see that the code ran. No limit was changed and no registered run was repeated.

**Not run.** A solver run on an imported periodic mesh (not in the registration).

**Size (actual):** partial; 0; 0; 2; 140000. One amendment, inside this registration.

**Decision by the registered rule: partial.** Every clause holds on the corrected inputs (c2 and c5 on the translational
sample only after amendment 1). The defaults are bit-identical (DH, H1, H1b, DE, B1) and every mutation is caught. But the
rule requires no amendment, and one was needed.

### Open questions for the maintainer

Questions 1 and 3 above stay open, because each widens the scope. Question 1, both sides of a link in one physical group:
recommended (a), note it and leave it unpaired; splitting belongs with F-1027. Question 3, a link with an empty node map:
recommended (b), pair it geometrically through the matrix, as a follow-up item. Question 2 was taken at (a).

### For the lead: roadmap entries

> Status of F-1025: partial.

> ADR 0936, 2026-11-30, partial: the Gmsh reader reads $Periodic of MSH 2.2 and 4.1, ASCII and binary (manual chapter 10, sections 10.1 and 10.3.1), and makes translational and rotational pairs with axis, origin and angle recovered from the matrix and checked against the node map (sector: angle 2.2e-16, face centres 4.2e-16 of L_ref; tet channel 4.5e-17; limit 1e-12); unmappable links noted (six negative controls); defaults bit-identical, 7 of 7 mutations caught; the hex channel sample needed amendment 1 (no node map written by Gmsh).

> Gap of F-1025: Met only after amendment 1: Gmsh 4.15.2 wrote the transfinite hex channel's periodic link without node pairs, so the registered channel checks P1 and F1 missed (held as known-miss records) and a tet channel sample replaced it. Links with an empty node map, as Gmsh writes for transfinite periodic surfaces, are noted and left unpaired.

> Follow-up: "Gmsh periodic links without a node map paired through the file's matrix"; deps F-1025; acceptance: Every limit not stated here is registered in the ADR before the run. A Gmsh surface link whose node map is empty is paired by matching the two patches' faces through the link's affine matrix and is noted as matched geometrically; on the transfinite hex channel samples of ADR 0936 the pair is made in all four flavours and the matched face centres agree after the transform to 1e-12 relative; a link whose faces do not match is noted and left unpaired; files that read a pair through their node map keep their result.

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): question 1: option (a). Question 2: option (a). Question 3: option (b), entered as F-1060.

Merged at 74d8a343.
