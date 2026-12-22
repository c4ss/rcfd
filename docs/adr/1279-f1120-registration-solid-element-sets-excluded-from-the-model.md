# ADR 1279: F-1120 registration: element sets of a solid case excluded from the structural model

Status: **REGISTERED 2026-12-22, written before any code of F-1120 and before any run of its checks.** Nothing of the item was
compiled or run before this text. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1120-solid-set-excluded.md` ([the brief](briefs/f1120-solid-set-excluded.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1120-solid-set-excluded`, base
879e61daf, scratch folder `E:/projects/cfd/w49i-work/f1120-solid-set-excluded-scratch`. The part is the whole item.

Size (agent): done; 0; 0; 1; 700000

(Expected done; no further registration; no test over two minutes; one question, the schema row and the registry entry.)

## The acceptance (F-1120, `docs/roadmap.json`)

> Every limit not stated here is registered in the ADR before the run. An optional key of the solid case lists element sets
> excluded from the model; their elements and the nodes no other element uses are dropped and the sets restricted to what
> remains; a cantilever with an excluded end block gives the displacement, stress and frequency bits of the same model meshed
> without the block (expected identical after the registered renumbering; a difference is a known miss with a diagnosis);
> constraints or loads left with no nodes are refused with the key and line. The solid schema's reference gains only the new
> key; that golden edit is additive and waits for the maintainer's word at the merge. Defaults keep their bits: a case, mesh or
> call that does not use the new capability gives the bytes it gave before, and baseline_hashes.rs and the case and mesh hash
> tables pass unedited.

Clauses: (a1) the key; (a2) elements, orphaned nodes and sets; (a3) the bits; (a4) the refusals; (a5) the schema's reference;
(a6) the defaults.

## What was read

AGENTS.md, the rules and the brief, whole; F-1117 and F-1120 in `docs/roadmap.json`; ADR 1276 whole, ADR 1271 (registration
part) and the rows of ADR 0942 on exclusion. The code: the reading, building and running parts of `solid_case.rs`, its
modules `fatigue_fields.rs`, `nl_retry.rs` and `mass_props.rs`; `validate_case/participation.rs` and the solid half of
`validate_case.rs`; `features.rs`, `feature_catalogue.rs`; `rcfd-fem/src/mesh.rs` and the box and Tet10 builders;
`solid_differences` of `rcfd-io/src/native_mesh.rs`; `inspect_solid_case`. The tests named below. The item adds no numerical
method, so no published source is needed: the design is index arithmetic. No vendor document was read.

**Facts found before the design.**

1. No schema of the solid case can gain a row. `s1_schemas_gain_only_the_new_keys` (`solid_case_nl_transient_f1142.rs`) pins the
   digests of `schema()`, `intermediate_schema()` and `nonlinear_schema()`; `solid_node_set_selectors_f1028.rs`,
   `solid_rigid_modes_f1080.rs` and others pin the first two again.
2. No feature whose key is outside those three schemas can enter the registry. `r1` of `list_features_f1114.rs` wants every
   registry feature in the reply; its `r2` and `l4` of `list_features_f1026.rs` look up every case and attachment path of the reply in the
   three schemas, which the tests name themselves. Such an entry fails one or the other whatever the library does. `e2` in
   `participation.rs` also pins the number of solid rows of `ROLE_FEATURES` at one.

## Design

**D1, the key** `mesh.excluded_sets`, a list of names of element sets of the mesh; absent or empty: nothing is excluded. It is in
`[mesh]` because it says which part of the mesh the model has. It applies to every mesh source. By fact 1 it is taken out before the
schema check and read from the raw file, as `mesh.prisms` (ADR 1153), `nonlinear.indefinite_retry` (ADR 1270) and
`fatigue.fields` (ADR 1271) are. The page `docs/solid-case-file.md` describes it; a schema listing does not show it.

**D2, the reduction.** After the mesh is read, mapped and given the case's node sets (`mesh_with_sets`, unchanged), and before any
property, material, constraint or load:

- `X` is the union of the elements of the named sets. The kept elements keep their order and are numbered from 0; so are the
  blocks, and a block without a kept element is dropped. Properties and shell references of kept blocks are carried over.
- A node is dropped when an element of `X` uses it and no kept element does. A node that no element used stays, since the
  exclusion did not orphan it. The kept nodes keep their order: node `n` becomes `n` less the number of dropped nodes below it. This is
  the registered renumbering.
- A node set keeps its kept nodes, an element set its kept elements, a surface set the faces of its kept elements, each in its
  order. A set left empty is not in the reduced mesh.

*Why the bits are equal.* Let `M'` be the mesh made without the block. The map above is strictly increasing. If the nodes and
elements of `M'` stand in the order they have in the full mesh, `M'` is the image of the full mesh under it, and the two `SolidMesh` are
equal as values. Everything after (assembly, ordering, factorisation, eigensolver, output) is a function of the mesh and the case, so
the results are equal bit for bit. A mesher that numbers `M'` in another order gives another elimination order, and then only
rounding separates the results; row O measures that and does not claim bits.

*Order for quadratic meshes.* `upgrade_to_tet10` numbers mid-edge nodes by first appearance in element order. In the grid below, with
`x` running fastest, the first cell that has an edge of the interface plane is a cell of the beam, and both cells at the
plane have the same edges there; so the kept mid-edge nodes appear in the order they have without the block. The same holds for the
Hex20 upgrade.

**D3, materials and properties of an excluded region.** An entry of `materials`, `orthotropic_materials`,
`viscoelastic_materials`, `creep_materials` or `properties` whose element set has no kept element is left out: it describes only
what was excluded, and the user switches a region off without deleting its material. An entry whose set the mesh never had is
refused as today.

**D4, refusals**, each with key and line.

- At `mesh.excluded_sets`: a value that is not a list of non-empty strings; a name twice; a set the mesh does not have (with the sets
  it has); no element left.
- At the key that names the set, when the set existed and the exclusion emptied it: `constraints.<n>.set`, `loads.<n>.set`,
  `linear_constraints.<n>.set`, `rigid_sets.<n>.set`, `supports.<n>.set`, `cyclic.low`, `cyclic.high`,
  `superelements.<n>.set`, `reduction.interface`, `radiated_sound.set`, `random_vibration.set` and `mass_properties.sets`. The
  message names the set and `mesh.excluded_sets`. All of them are reported together with the other problems of the build, one per key.

A set that keeps some members is used with what it keeps, as the acceptance says ("restricted to what remains"). So a nodal force acts
on fewer nodes and a traction on less area.

**D5, the role `excluded`** (F-1117, ADR 1276) of an element set named by the key, in `validate_case` and `inspect_mesh`; rigid and excluded is
VC260 with both paths. By fact 2 the registry entry and its row in `ROLE_FEATURES` are **held**. The role comes
from a second, one-row table `BESIDE_SCHEMA` in `participation.rs`, for keys read beside the schema, whose row holds role, path and
region kind; `derive` reads it after the registry's rules. When the maintainer lets the schema gain the key, the row moves to
the registry. Both replies keep listing the regions of the full mesh.

Code: a new module `crates/rcfd-api/src/solid_case/excluded_sets.rs`. In `solid_case.rs`: the `mod` line, the key taken out, the errors
of the key, and `build` split into `build` and `build_on(mesh)`. A build with the key makes a copy of the case without the entries of D3 and calls
`build_on` with the reduced mesh, so no table reader changes.

Choices taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation): the key's place and name, D3, the
second table of D5. None changes a default or a golden.

## The set-ups

Grid: cells 0.25 on a side, `ny = nz = 2`, node `i + (nx+1)(j + (ny+1)k)`, coordinates `0.25 i` and so on, exact in binary. The
full mesh has `nx = 16`: the beam is the first 12 columns (length 3), the end block the last 4. The mesh "without the block" is made
by the same generator with `nx = 12` and never passes through the new code. Full mesh sets: element sets `all`, `beam`, `tip`; node and
surface set `root` (x = 0); surface set `loaded` (the faces of the beam at x = 3, inside the full mesh); surface set `side` (z = 0, beam and block);
surface set `tipface` and node set `tipnodes` (x = 4). The small mesh: `all`, `beam`, `root`, `loaded`, `side`. Meshes go
to native files. Steel: 2e11, 0.3, 7850. The block has its own material (7e10, 0.33, 2700).

| Mesh | Full | Without the block |
| --- | --- | --- |
| H8 | one Hex8 block | the same generator, `nx = 12` |
| T4 | each cell in six Tet4; `quadratic = true` in the case, so Tet10 | likewise |
| H20 | H8 upgraded to Hex20 | likewise |
| B2 | the end block as block 0 of the mesh and the beam as block 1; `properties` on `beam` (incompatible) and on `tip` (full) | one block, `properties` on `beam` |
| GM | Gmsh 2.2 text, physical volumes `beam` and `tip`, node tags of the full grid | Gmsh text with the beam's nodes and elements only, tags and order kept |
| GO | as GM | the beam's nodes in the reverse order of the file |

Load cases: static with `root` held, traction (0, 0, -1e5) Pa on `loaded` and gravity (GM and GO: a nodal force on a box node set at x = 3, since
an inner surface of a Gmsh file is no surface set); modal with 6 modes. Further analyses on H8: `[nonlinear]` in 2 steps, `[harmonic]`,
`[rotating]`, `[buckling]`.

## Checks

Tests: `crates/rcfd-api/tests/solid_case_excluded_sets_f1120.rs` (all but V) and `crates/rcfd-mcp/tests/excluded_role_f1120.rs` (V).

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| M1 (a2) the built model's mesh of H8, T4, H20 and B2 with the key against the mesh without the block, by `solid_differences`, with block properties | 0 differences on 4 meshes | acceptance ("identical after the registered renumbering") | 0 | exact | code verification |
| M2 (a2) a node that no element uses stays; an excluded pair of sets that overlap gives their union; `tipface` and `tipnodes` are gone | as stated | D2 | as stated | exact | code verification |
| S1 (a3) static, H8, T4, H20, B2, GM: bits of the displacement, the integration-point stress and the reactions; the `.vtu` bytes; the report without `outputs` | 0 differing values on 5 meshes | acceptance (displacement and stress bits) | 0 | exact | code verification |
| F1 (a3) modal, the same 5 meshes: bits of the 6 frequencies and of the modes; the `.vtu` bytes; the report without `outputs` | 0 differing values on 5 meshes | acceptance (frequency bits) | 0 | exact | code verification |
| A1 (a3) the four further analyses on H8: report without `outputs`, and `.vtu` bytes where one is written | equal, 4 of 4 | acceptance | equal | exact | code verification |
| O1 GO, static and modal: largest relative difference of the displacement (by the largest magnitude, nodes matched) and of the frequencies | `<= 1e-8` | tolerances row 2, same discrete problem by two routes | 1e-11 | 1e3 | code verification |
| R1 (a4) the 12 keys of D4 on the emptied set, each in a case of its own: one diagnostic at that path, its line in the text, the message with the set and `mesh.excluded_sets` | 12 of 12 (with `loads` by traction and by nodal force and `supports` by spring and by foundation: 14 cases) | acceptance ("refused with the key and line") | 14 | exact | code verification |
| R2 (a4) the key: not a list, a number in the list, an empty name, a name twice, an unknown set, every element excluded: one diagnostic at `mesh.excluded_sets` and its line; a load on `tipface` through `run_solid_case_any` writes no file; two emptied sets give two diagnostics | 6 of 6, 0 files, 2 | acceptance; D4 | as stated | exact | code verification |
| R3 (D3) a material on a set the mesh never had is still refused at its key; the material and property of `tip` are not | as stated | D3 | as stated | exact | code verification |
| N1 negative control: H8 without the key against the mesh without the block, relative difference of the first frequency; and M1's comparison on that pair | `> 1e-3`; at least one difference | tolerances (negative control of S1, F1, M1) | 0.44 ((3/4)^2 for a uniform beam) | 440 | code verification |
| U1 (a6) H8 with `excluded_sets = []` against no key: `.vtu` bytes and report without `outputs` | equal | rule 3 | equal | exact | unchanged default output |
| V1 (D5) `validate_case` and `inspect_mesh` on GM's file with `tip` excluded: `tip` `excluded`, every other set `deformable`; without the key all `deformable`; a rigid set over the whole mesh as well: one VC260 on `tip` with both paths, and `role_error` | as stated | acceptance of F-1117 (roles; "rigid and excluded" an error with both paths) | as stated | exact | code verification |
| V2 `validate_case` on a load left without a node: VS110 with `loads.<n>.set` and its line; on a key that is not a list: VS100 | as stated | acceptance ("refused with the key and line") | as stated | exact | code verification |
| D1 (a6) unedited, rcfd-api: `solid_case_nl_transient_f1142`, `si_solid_case_default_bits`, `si_solid_case_dynamic_default_bits`, `solid_case_part2_default_bits_f435`, `solid_case_advanced_default_bits_f435`, `solid_case_hyperelastic_default_bits_f621`, `solid_case_nonlinear_default_bits_f973`, `f616_superelement_case_default_bits`, `solid_node_set_selectors_f1028`, `solid_node_set_box_default_f1028`, `solid_rigid_modes_f1080`; rcfd-mcp: `solid_nl_transient_f1144` | pass | acceptance; rule 3 | pass | exact | unchanged default output |
| X1 unedited, rcfd-api: `feature_registry_f1108`, `feature_registry_f1112`, `feature_registry_f1113`, `si_solid_case`, `solid_case_fatigue_fields_f533`, `solid_case_inertia_f842`, `solid_case_prisms_f1160`, `set_inertia_f1068`, `validate_case_mesh_topology_landing_f1079`, `analysis_setup_f1123`, `--lib`; rcfd-mcp: `region_roles_f1117`, `setup_graph_f1076`, `validate_case_corrected_f1032`, `validate_case_f1032`, `validate_case_feature_rules_f1116`, `list_features_f1114`, `list_features_f1026`, `solid_tools_f405`; rcfd-cli: `solid_cli_f405`, `docs_site` | pass | rule 7 | pass | exact | unchanged default output |
| BH `baseline_hashes`, unedited | pass | acceptance | pass | exact | unchanged default output |
| H1 the held entry, tried on the worktree and taken out: a registry feature `excluded_sets` with the path of D1; `feature_registry_f1108`, `list_features_f1114` and `list_features_f1026` run on it | which tests fail is recorded; no limit | the brief ("report that part as held") | `a1`, `r2`, `l4` | none | code verification (a record) |

No row is a validation: the acceptance claims no agreement with a measured case.

**Mutations** (rule 16), each on the worktree with the file restored. MU1 is committed as
`crates/rcfd-api/tests/solid_case_excluded_sets_f1120.mutation.patch`.

| Id | Change | Must be caught by |
| --- | --- | --- |
| MU1 | the orphaned nodes are kept | M1 |
| MU2 | element and surface sets keep the old element numbers | M1 (B2) |
| MU3 | the kept nodes are numbered in reverse | S1 or M1 |
| MU4 | the check for emptied sets is left out | R1 |
| MU5 | the materials and properties of the excluded set are not left out | S1 |
| MU6 | a node of `X` is dropped although a kept element uses it, or refused | M1 or S1 |
| MU7 | the row of `BESIDE_SCHEMA` removed | V1 |

**The run.** Release, `CARGO_BUILD_JOBS=2`, one build, each test once; `python scripts/fmt_check.py` and clippy with `-D warnings`
for `rcfd-api` and `rcfd-mcp`; `git apply --check` on every tracked `*.mutation.patch`; `scripts/roadmap_proposals.py check`;
`scripts/process_report.py --check`. Then one hosted gate, whose result the lead reads.

## Decision rule

**Done** when every row with a limit is met and each mutation is caught. **Partial** when a row misses or is not run; a miss is kept as an
ignored `*_known_miss` test with its limit and is diagnosed. Clause a5: the schema's reference gains nothing, because the
key is read beside the schema (fact 1), so no golden edit waits; the report says this and that the registry entry is held.

## What is not covered

The key in the schema listing, the Studio inventory and `list_features` (held). The information VC210 ("named by no feature") that
`validate_case` gives for an excluded set, since it reads the registry. The role of a set that lies inside an excluded set under another
name (it stays `deformable`: a role is by name, ADR 1276). Parts that the exclusion leaves loose are found by the
rigid-motion check as today. Node and element numbers in reports are those of the reduced mesh. Superelements and reductions on a
reduced mesh are only checked for their refusals.

## Amendment 1 (2026-12-22), after the first run and before any corrected run

The registered run was made once on the commit after the registration. The 35 unedited test binaries passed. Of the new tests M1, M2, A1, O1, R1, R2, R3, N1,
V1 and V2 met their limits. Three tests failed. The limits below are the registered ones; no library code changes.

**S1, defect of the set-up (stress).** The test read `StaticResult::stress()`, which a run of the case file leaves empty: 0
of 0 values were compared. The test's own guard (a list must not be empty) reported it. The stress at the integration points
comes from `rcfd_fem::recover::IntegrationPointField` instead, the field the report and the `.vtu` are made from.

**U1, defect of the set-up.** The case kept the block with its own material, and a static report of two touching materials is
refused by the nodal average (`output.report`), with or without the key. The corrected case has one material on `all`.

**S1 and F1 on GM, a miss.** 324 of 351 displacement values, 27 of 351 reactions, 6 of 6 frequencies and 1932 of 2106 mode values differ, and the files differ. H8, T4,
H20 and B2 gave 0 differences in every list that was not empty, and equal files. *Diagnosis, from the two `.vtu` files:* the
points are equal; 44 of the 48 cells are equal; the 4 cells at the plane x = 3 have the same 8 nodes in another local order.
The `.msh` file is read into the face-based mesh, and `rcfd_fem::convert::from_mesh` starts each hexahedron from the first face of its
list (`hex_nodes`, ADR 0413 D2). The plane x = 3 is an inner face in the full file and a boundary face in the other, so
the first face of these cells is another one. The element is the same, summed in another order. The difference arises before the exclusion, in
the reader, and D2 does not claim it away: `M'` is not the image of the full mesh in the local node order. Changing `from_mesh`
would change default bits, so the miss stays.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| S1c S1 with the stress of `IntegrationPointField`, H8, T4, H20, B2 | 0 differing values on 4 meshes | S1 | 0 | exact | code verification |
| F1c F1 on H8, T4, H20, B2 | 0 differing values on 4 meshes | F1 | 0 (seen in the first run) | exact | code verification |
| S1g, F1g S1 and F1 on GM, kept as ignored `*_known_miss` tests | 0 differing values | S1, F1 | missed | none | code verification |
| G1 the diagnosis on GM: points and sets equal, the cells equal as sets of nodes, a cell with another local order only at x = 3, at least one such cell; displacement, stress at the nodes (the report's largest von Mises stress) and frequencies, relative | as stated; `<= 1e-8` | tolerances row 2, as O1 | 1e-13 | 1e5 | code verification |
| U1c U1 with one material on `all` | equal | U1 | equal | exact | unchanged default output |

The tests `s1_static_bits`, `f1_modal_bits` and `u1_an_empty_list_is_no_key` stay as ignored records. By the registered rule the item
is **partial** if S1g and F1g stay missed, whatever the other rows give.

## Amendment 2 (2026-12-22), after the run of amendment 1 and before the run of G1c

S1c, F1c and U1c met their limits; S1g and F1g missed as recorded. **G1 missed one clause**, "sets equal"; its other clauses met (4 cells in
another local order, all at x = 3; displacement 9.6e-14, largest von Mises stress 7.9e-14, frequencies 1.0e-14). A probe on the worktree, not committed, found the
set: `defaultFaces`, the patch in which the `.msh` reader puts every boundary face without a name. Without the block the
cut is an unnamed boundary, so its 4 faces and the one node inside it are in the patch (100 faces, 105 nodes); with the key they are not (96, 104), since the
reader saw the whole part. The case does not name the set, so it has no part in the miss of S1 and F1. It is a second
difference by the reader that amendment 1 did not see, and the page now says it.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| G1c G1 with the sets compared by name, `defaultFaces` apart; that surface set has 4 faces more without the block, its node set the node (3, 0.25, 0.25) more | as stated; `<= 1e-8` | G1 | 1e-13 | 1e5 | code verification |

`g1_the_gmsh_miss_is_the_local_node_order_at_the_cut` stays as an ignored record.

*Correction to amendment 1:* the first run had 36 test binaries, 34 of them unedited files or `--lib`, not 35.

## Addendum 1: results (2026-12-22)

Release build, Windows. Each registered run was made once; the corrected rows have the runs of the two amendments. The run of amendment 1 also ran
`s1_static_bits` again, because its name matched the filter; it gave the numbers of the first run. The
regression runs after the mutations, on the restored tree, are repeats of rows already decided.

| Check | Limit | Measured | Met |
| --- | --- | --- | --- |
| M1 | 0 differences, 4 meshes | 0 on H8, T4, H20, B2 | yes |
| M2 | as stated | as stated (unit test in `excluded_sets.rs`; `tipface`, `tipnodes` and `tip` gone in M1) | yes |
| S1 | 0 differing values, 5 meshes | displacement and reactions 0 on 4 meshes; stress not compared (empty list); GM 324 of 351 and 27 of 351 | no: defect of the set-up, and the GM miss |
| S1c | 0 differing values, 4 meshes | 0 in displacement, stress (2304, 6912, 7776, 2304 values) and reactions; files equal | yes |
| S1g | 0 differing values, GM | displacement 324 of 351, stress 2283 of 2304, reactions 27 of 351; files differ | no: known miss, diagnosed |
| F1 | 0 differing values, 5 meshes | 0 on 4 meshes; GM 6 of 6 frequencies, 1932 of 2106 mode values | no: the GM miss |
| F1c | 0 differing values, 4 meshes | 0; files equal | yes |
| F1g | 0 differing values, GM | 6 of 6, 1932 of 2106; files differ | no: known miss, diagnosed |
| G1 | sets equal; 1e-8 | one set differs (`defaultFaces`); 9.6e-14, 7.9e-14, 1.0e-14 | no: diagnosis incomplete, amendment 2 |
| G1c | as stated; 1e-8 | 4 cells in another local order, all at x = 3; 96 and 100 faces, one node more; 9.6e-14, 7.9e-14, 1.0e-14 | yes |
| A1 | equal, 4 of 4 | equal: nonlinear, harmonic, rotating (report and `campbell.csv`), buckling | yes |
| O1 | 1e-8 | displacement 9.6e-14, frequencies 9.3e-14 | yes |
| R1 | 14 cases | 14 | yes |
| R2 | 6 of 6; 0 files; 2 | 6; 0; 2 | yes |
| R3 | as stated | as stated | yes |
| N1 | > 1e-3; at least one difference | 0.237 (36.59 Hz against 47.95 Hz); 6 differences | yes |
| U1 | equal | refused by the nodal average, no comparison | no: defect of the set-up |
| U1c | equal | equal | yes |
| V1, V2 | as stated | as stated | yes |
| D1, X1, BH | pass | 34 unedited binaries pass; `baseline_hashes` 3 passed | yes, with the remark below |
| H1 | a record | the entry fails `a1` (line 47) and `n1` (246) of `feature_registry_f1108.rs`, `r2` (383) of `list_features_f1114.rs`, `l4` (549) and `n1` (617) of `list_features_f1026.rs` | none |

*Remark on D1.* `solid_node_set_box_default_f1028` has one test, an ignored record of ADR 1001, so its pass checks nothing.
The estimate of N1 (0.44) was for a uniform beam; the block is of a lighter material, which gives less.

**Mutations.** All seven were caught, by at least the test the registration names: MU1 by M1 (committed as the patch), MU2 by M1, MU3 by M1 and S1c, MU4
by R1, MU5 by S1c, MU6 by M1 and S1c, MU7 by V1.

**Deviations.** After its context was summarised the agent wrote the registration and the first code before reading the brief and the rules again; it
did so before the first registered run and found nothing to change. The runs of S1, U1 and G1 failed first by faults of the tests
or of the diagnosis and are kept as ignored records. No existing test, golden or hash table was edited. The schema reference gains no row
(clause a5): the key is read beside the schema.

Size (agent), actual: partial; 2 amendments; 0; 1; 700000

(The bytes read are an estimate.)

**Decision by the registered rule: partial.** S1g and F1g miss. Every other clause of the acceptance is met. The
acceptance names such a difference "a known miss with a diagnosis", so the lead may read it as met; the registered rule does not.

## Open questions for the maintainer

1. **May the solid schema gain `mesh.excluded_sets`, with the registry entry of the role?** It changes the digests in
   `solid_case_nl_transient_f1142.rs`, `solid_node_set_selectors_f1028.rs`, `solid_rigid_modes_f1080.rs` and
   `solid_case_nonlinear_default_bits_f973.rs`, which are existing tests.
   (a) Keep the key beside the schema: no test changes; the schema listing, the Studio and `list_features` do not show the key, and `validate_case` gives an
   excluded set the information VC210. (b) One merge that adds the keys now read beside the schema as rows, re-records those digests, and
   moves the row of `BESIDE_SCHEMA` to the registry and `ROLE_FEATURES` (the count in `e2` of `participation.rs` changes too).
   Recommendation: (b), once for all such keys, after F-1121 and F-1122 have landed. The case file works the same under both.

## For the lead: roadmap entries

Status: partial.

> ADR 1279, 2026-12-22, partial: `mesh.excluded_sets` leaves element sets, and the nodes only they use, out of a solid model; a cantilever with its end block excluded gives every bit of displacement, stress, reactions, frequencies and modes of the mesh made without it on Hex8, Tet10, Hex20 and a two-block mesh, emptied references are refused at key and line, and Gmsh hexahedra differ by rounding (1e-13), a known miss of the reader.

Gap:

> On a Gmsh .msh file of hexahedra the bits are missed (324 of 351 displacement values, 6 of 6 frequencies; relative 1e-13): convert::from_mesh starts the cells at the cut from another corner when the cut is a boundary. The key is read beside the schema, because existing tests pin the solid schema digests, so the schema listing, the Studio and list_features do not show it; the registry entry of the role `excluded` is held for the same reason.

Follow-ups: none proposed. The Gmsh miss would need another local node order in `from_mesh`, which changes default bits.
