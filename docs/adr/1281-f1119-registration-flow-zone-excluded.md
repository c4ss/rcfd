# ADR 1281: F-1119 registration: cell zones excluded from the flow, removed before the run, their cut faces a patch

Status: **REGISTERED 2026-12-22, written before any code of F-1119 and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1119-flow-zone-excluded.md` ([the brief](briefs/f1119-flow-zone-excluded.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1119-flow-zone-excluded`, base
879e61daf, worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1119-flow-zone-excluded`, scratch folder
`E:/projects/cfd/w49i-work/f1119-flow-zone-excluded-scratch`. The part is the whole item.

Size (agent): done; 0; 0; 1; 900000

(Expected done; no further registration; no test over two minutes; one question, the held role row; about 900 000 bytes
read.)

## The acceptance (F-1119, `docs/roadmap.json`)

> Every limit not stated here is registered in the ADR before the run. An optional key of the flow case lists cell zones
> excluded from the flow; the mesh is reduced to the other cells before the run, the faces between kept and removed cells
> becoming a patch named after the zone, which boundaries must condition (refused, located, when it does not); a box mesh with
> an inner block excluded gives the topology and geometry of the same box built without that block (after the registered
> renumbering) and its run within 1e-12 relative of the run on that mesh; a zone that empties the mesh or disconnects it is
> refused with its place. The schema golden gains only the new key; that golden edit is additive and waits for the
> maintainer's word at the merge. Defaults keep their bits: a case, mesh or call that does not use the new capability gives
> the bytes it gave before, and baseline_hashes.rs and the case and mesh hash tables pass unedited.

## What was read

AGENTS.md, the rules and the brief, whole; the entries of F-231 and F-1115 to F-1119; ADR 0942's lines on
`cfd-excluded-region`; ADR 1276 whole. The code: `rcfd-mesh/src/mesh.rs` (types, `from_topology`, `from_cell_faces`,
`validate`), `edit.rs` and `gen.rs` in part; `rcfd-fv/src/geometry.rs` (`periodic_pairs`); of rcfd-api `sim.rs` (`build_mesh`,
`Simulation::new`), `mesh_interfaces.rs`, `periodic_pairs.rs`, `mesh_transform.rs`, `comp.rs` in part, `features.rs`,
`validate_case.rs`, `participation.rs`, `setup_graph.rs`, `feature_rules.rs`; `rcfd-workspace/src/inventory.rs`. No published
source is needed: the item adds no numerical method, only a subset of a mesh, derived below. No vendor document was read.
Nothing was built or run.

**No subset function exists.** F-231 (`rcfd_mesh::edit`) merges, transforms, extrudes and splits patches; its own note names
the separation of cell zones as not done. `mesh_interfaces.rs::block` and its copy in `sim/sliding.rs` split two blocks that
share no node: they make no cut faces and drop periodic pairs and face zones.

## Design

- **D1, the key.** An optional table `[mesh.exclude]` with one list `zones` of cell zone names, default empty. An optional
  field must be an object (`Schema::optional`), so the list sits in a table of its own; a case without it keeps its data,
  text and hash (ADR 0155).
- **D2, the place.** `build_mesh` reduces the mesh after the file, the scale, `mesh.periodic_pairs` and `mesh.interfaces` (or
  the generator) and before `[mesh.transform]`. Everything that builds a case's mesh sees the reduced one: the run, `rcfd
  check`, the preview, `validate_case`, `inspect_mesh`.
- **D3, the renumbering**, a new module `rcfd_mesh::subset`. The removed cells are the union of the zones. Kept cells keep
  their order. Kept internal faces keep their order: the map of kept cells is increasing, so the order by (owner, neighbour)
  that `Mesh::validate` asks for is kept. Then every old patch with a face left, its faces in their order and its kind, partner
  and rotation unchanged; a patch with no face left is dropped. Then one patch per zone, in the order of the list, of kind
  wall, named after the zone: the faces between a kept cell and a cell of the zone, in their old order. A cell in two of
  the zones belongs to the first in the list. A cut face whose kept cell was the neighbour has its loop reversed, because its
  normal must leave the kept cell. A zone that touches no kept cell gives no patch. Points of no kept face are dropped, the
  others keep their order. Cell zones, face zones (cut faces included) and node sets are renumbered; the listed zones and a
  set with nothing left are dropped.
- **D4, connection.** Two cells are connected when they share an internal face or a face pair of a periodic patch, the only
  ways a flux passes. A mesh can have separate parts before the reduction (the blocks of a mixing plane); the rule is
  that no such part is left in more than one piece. Removing a whole part is allowed.
- **D5, refusals**, at `mesh.exclude.zones` with the zone named in the message. From the settings: an empty name, a name listed twice,
  and the key together with `[mesh.sliding]`, `[dynamic_mesh]` enabled, `[mesh.adapt]`, `[mesh.overset]` or `[cosim]`. These build or move
  their meshes on paths that do not call `build_mesh` alone, so the key would be ignored or is not checked there. From the mesh: no
  such cell zone; a zone without cells; no cell left; a part split (the number of pieces and the place of the smallest);
  a patch that already has the zone's name; a periodic face removed without its partner. When several zones are listed, the one
  named is the first from which every longer prefix of the list still fails.
- **D6, the condition.** `Simulation::new` refuses a cut patch without a `boundaries` entry at `boundaries.<zone>`, before
  anything else reads the mesh. The incompressible solvers refuse any such patch today; the compressible ones do not.
- **D7, the registry.** One feature `excluded_zones` (flow, switch `mesh.exclude.zones`, off when empty, attached to a cell zone),
  with the conflicts of D5 written in the feature. It appears in `list_features`; `validate_case` gives VC250 on a conflict.
- **D8, `validate_case` and `inspect_mesh`.** The reduced mesh does not hold the excluded zone, so VC200 would call the key's
  own name missing: the key's references are left out of that check when the mesh was built, which has checked them. Any other
  key that names the zone gets VC200 or VC220 as for any missing zone. The set-up graph gets the zone as a region node of state
  `excluded`, and `inspect_mesh` with the case a region {`entity`: `cell_zone`, `name`, `size`: 0, `state`: `excluded`}.
- **D9, the role, held.** The row `("excluded_zones", "excluded")` of `ROLE_FEATURES` makes `rules("flow")` 3 long, and the existing
  unit test `e2_every_role_feature_is_in_the_registry` (`participation.rs`) asserts `(2, 1)`. By the brief the test is not edited
  and the row is **held**. `derive` is prepared for it: a rule whose role is `excluded` adds the regions it names that the mesh no
  longer has. The row is applied once in the worktree for check H1 and taken out again.

Taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation): the table of D1, the refusal of a name clash
rather than a second name, the first zone's right to a shared cell, D4's rule for meshes in several parts.

## The meshes

`box_mesh` and `box_2d` with cell zones added, written as native mesh files. The comparison mesh of each is built in the test
from the kept cells alone by `Mesh::from_cell_faces`, a route that uses no code of D3: its points are the lattice nodes of kept
cells, x fastest; its cells the kept cells in the same order; its patches listed in D3's order.

| Mesh | Grid | Zones excluded |
| --- | --- | --- |
| A | 12 x 8 x 6 on 0.9 x 0.5 x 0.4 | `block`: cells 4..7, 3..5, 2..4, inside the box |
| B | 16 x 9 x 1 (`box_2d`) on 1.1 x 0.7 | `a`: 5..8 x 0..3, on the wall `ymin`; `b`: 7..10 x 0..4, overlapping `a` in 7 x 0..3 |
| C | 10 x 6 x 1 on 1.0 x 0.6 | `front`: the column x = 0, so that `xmin` is lost whole |
| D | 10 x 6 x 1, periodic in x | `bar`: 4..6 over the full height; the rest is connected through the pair only |
| E | 10 x 6 x 1, periodic in y | `pin`: 4..6 x (0 and 5), on both patches of the pair; `half`: 4..6 x 0 only |

Runs. RA on A: steady `simplec`, `linear_upwind`, energy on, inflow at `xmin`, outlet `xmax`, the block a no-slip wall at a fixed
temperature, 60 iterations. RB on B: `piso`, 20 steps, energy on, `a` and `b` walls at different temperatures.

## Checks

The tests are `crates/rcfd-api/tests/mesh_exclude_f1119.rs`, `crates/rcfd-mcp/tests/excluded_zone_f1119.rs` and unit tests
in the new modules.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| T1 topology of A to E (`pin`) against the comparison mesh: points, owners, neighbours, loops (same turn, any first vertex), patches with name, kind, start, size, partner | 0 differences | acceptance ("gives the topology") | 0 | exact | code verification |
| T2 geometry of the same: face centres, area vectors, cell centres, volumes | 1e-12 relative to the largest value | acceptance ("and geometry"); tolerances row 2 | 1e-15 | 1000 | code verification |
| R1 runs RA and RB on the reduced mesh and on the comparison mesh: U, p, T, largest difference over the largest value; the same number of iterations or steps | 1e-12; equal | acceptance ("its run within 1e-12 relative") | 1e-14 | 100 | code verification |
| Z1 zones: a cell zone, a face zone and a node set that cross the block, renumbered; those inside it dropped | equal to the lists written in the test | acceptance (the mesh "reduced to the other cells") | equal | exact | code verification |
| K1 refusals of D5: each at its path, with the zone named; two zones that empty or split the mesh only together name the second; `bar` without the periodic pair is refused, with it accepted; `half` refused | as stated | acceptance ("refused with its place") | equal | exact | code verification |
| K2 the cut patch without `boundaries`: `simplec`, `piso` and compressible refused at `boundaries.block`; with it, set up | as stated | acceptance ("refused, located") | equal | exact | code verification |
| K3 a source on the excluded zone is refused at its key | as stated | D8 | equal | exact | code verification |
| V1 `validate_case` on A's case: `ok`, no VC200; `block` a graph node of state `excluded`; a porous source on `block` gives VC200 or VC220 at its key; with `dynamic_mesh.enabled` VC250 | as stated | the brief | equal | exact | code verification |
| V2 `inspect_mesh` on A's case: `block` once as a zone of state `excluded`, once as a patch of 32 faces | as stated | the brief | equal | exact | code verification |
| V3 `list_features` holds `excluded_zones` with its switch and attachment | as stated | the brief | equal | exact | code verification |
| H1 the held row, applied for this check only: `block` has the role `excluded` in both replies; with a solid on it VC260 with both paths. In the committed code the same through `derive_by` in a unit test | as stated | the brief; F-1117 | equal | exact | code verification |
| D1 `zones = []` and no table: the same mesh hash; a case without the table: text, JSON and hash without a trace of it; `case_hashes_w48u`, `w48v_case_hashes` unedited | equal; pass | acceptance ("defaults keep their bits") | equal | exact | unchanged default output |
| BH `baseline_hashes`, unedited | pass | acceptance | pass | exact | unchanged default output |
| S1 the Studio inventory gains the row `case:mesh.exclude.zones` and loses or changes none | 1 added, 0 removed | acceptance ("gains only the new key") | 1; 0 | exact | unchanged default output |
| X1 rcfd-api, unedited: `feature_registry_f1108` to `_f1113`, `_f1140`, `_f1230`, `case_schema_page`, `rules_w19c`, `mesh_interfaces_f1030`, `mesh_params`, `mesh_transform_w48u`, `motions_connectors_f1069`, `sliding_named_interface_f1031`, the three `validate_case_mesh_topology` files | pass | rules 3 and 7; the brief | pass | exact | unchanged default output |
| X2 rcfd-mcp, unedited: `region_roles_f1117`, `setup_graph_f1076`, `inspect_mesh_f1023`, `inspect_mesh_recipe_f1089`, `inspect_mesh_families_f1158`, `validate_case_f1032`, `validate_case_corrected_f1032`, `validate_case_feature_rules_f1116`, `rotor_rules_f1033`, `list_features_f1026`, `list_features_f1114`, `overset_features_f312`, `tool_list_f275`, `golden_every_tool_f1001`, `doc_counts_f1021` | pass | rules 3 and 7 | pass | exact | unchanged default output |
| X3 `--lib` of rcfd-mesh, rcfd-api, rcfd-workspace, rcfd-mcp; `docs_site` of rcfd-cli; `npm test` of the Studio's unit specs that read the inventory | pass | rule 7 | pass | exact | unchanged default output |
| NC the comparisons of T1 and T2 on a comparison mesh whose block is one cell shorter, and on one with one point moved by 1e-9 | a difference each | tolerances (negative control) | differ | exact | code verification |

An existing test of X1 or X2 that the registry entry breaks is not edited: by the brief that part is then held and reported.

Mutations (rule 16), each on the worktree with the file restored after it. MU1 is committed as
`crates/rcfd-api/tests/mesh_exclude_f1119.mutation.patch`.

- MU1 a shared cell belongs to the last zone of the list: T1 (B) expected.
- MU2 the loop of a cut face is not reversed: T1 expected (the mesh does not validate).
- MU3 periodic pairs do not connect: K1 (`bar`) expected.
- MU4 the split is not checked: K1 expected.
- MU5 `Simulation::new` does not check the cut patch: K2 (compressible) expected.
- MU6 the conflict with `[mesh.adapt]` is not checked: K1 expected.
- MU7 `validate_case` checks the key's own names: V1 expected.

## Decision rule

Done when every row is met; the held row of D9 is not part of the acceptance and does not make the item partial, and the
report says in plain words that it is held. Partial when any other row misses or is not run; the miss is kept as an ignored
`*_known_miss` test with its limit and diagnosed. The hosted gate is started once at the end and its result is the lead's to read.

## What is not covered

The checks of participation (F-1118). Excluding cells chosen by box or register. The key with sliding, moving, adapted, overset
or co-simulated meshes: refused. Baffles: a zone without thickness has no cells. Validation against a measured case: the
item claims none.

## Amendment 1 (2026-12-22): three defective set-ups, written before the corrected runs

The first run of the registered tests (commit be56e75a5) met T1, T2, R1, K1, K2, K3, S1, V2, V3 and NC. D1, Z1 and V1 failed, each
through its test and not through the code under test. No limit changes; each old test stays as an ignored record.

- **D1.** The test looks for the word `exclude` in the text and JSON of a case without the table. The case names its mesh file
  under the temporary directory, and that run's temporary directory lies in the scratch folder
  `f1119-flow-zone-excluded-scratch`. Corrected (`d1_corrected`): the mesh file's path is taken out of the text before the search.
- **Z1.** Its row on node sets found none. A native mesh file keeps node sets in its own section (`NativeMesh::node_sets`), not
  in `Mesh`, and the case's reader takes the mesh alone, before and after this item, so the sets never reached the
  reduction. Corrected (`z1_corrected`): the mesh goes in memory through `mesh_exclude::apply`, the function `build_mesh` calls; every
  expected list is the same.
- **V1.** It asks for 500 settings rows a page. The reply then holds 473 rows, and `setup_graph` is `null`, which
  `docs/mcp-tools.md` states for a page that has used the size budget ("a smaller `limit` gives it more"). Corrected
  (`v1_corrected`): `limit` 1; the diagnostics are on every page.

## Amendment 2 (2026-12-22): the switch of the registry entry, written before its runs

D7 registered the switch `mesh.exclude.zones`, off when empty. With it X1 passed and X2 failed in three existing tests: `l4_...` and
`n1_the_schema_check...` of `list_features_f1026` and `r2_...` of `list_features_f1114`. A switch off when `empty` is a
collection whose entries are keys, and those tests ask the schema for `mesh.exclude.zones.{name}`, which a list of names does not have. A
switch off at the value `[]` was tried next, first without and then with a reader that takes it; `r3_...` of `list_features_f1114` fails
with it, because the JSON Schema gives no default for a list. Both trials are taken back; `features.rs` is not changed.

The form that the existing tests hold for a plain list is an optional table:

- **D7, corrected.** The switch is `mesh.exclude`, off when `absent`; the attachment stays `mesh.exclude.zones`. A table with an empty list
  then counts as on, so every conflict of the entry also asks that `mesh.exclude.zones` is not empty, as `mesh_exclude.rs::check` does.
- **V1, V3.** VC250 is given at the path of the switch, so V1 expects it at `mesh.exclude` (VC101 stays at `mesh.exclude.zones`), and V3
  expects the switch `mesh.exclude`. The two tests are changed in those strings only; both had passed with the first form.
- **D7e, added.** An empty list together with `[mesh.adapt]` gives no violation of `excluded_zones`; one zone gives one. Limit: equal; source: D7;
  kind: code verification.

All of X1, X2, X3, BH and the new tests are run again with the corrected entry.

## Amendment 3 (2026-12-22): a mesh on which a shared cell has cut faces, written before its run

MU1 (a shared cell belongs to the last zone) survived all tests. On mesh B every neighbour of the shared column 7 x 0..3 lies in `a` or `b`,
so no cut face depends on the owner of a shared cell, and D3's rule was not tested. Mesh B and its checks stay. Added:

- **Mesh F**, 10 x 6 x 1 on 1.0 x 0.6: `a` 3..6 x 2..4, `b` 5..8 x 2..4, inside the box. The shared cells 5 x 2..4 have one cut face
  below and one above. By D3 the patch `a` has 6 + 2 = 8 faces (three below, three above, two at its left) and `b` 4 + 2 = 6.
- **T1f, T2f**: T1 and T2 on F with the same limits, and the two patch sizes; with the list turned round (`b`, `a`) the sizes are `b` 8 and `a` 6.
- MU1 is run again; T1f is expected to catch it, and the committed patch names that test.

## Addendum 1: results (2026-12-22)

Release profile, on one shared Windows machine. Every row below is of the code at commit e894338b5, except where a row says otherwise.

| Check | Limit | Measured | Met |
| --- | --- | --- | --- |
| T1, T1f topology of A to F | 0 differences | 0 on each; F: patches of 8 and 6 faces in both orders of the list | yes |
| T2, T2f geometry | 1e-12 | at most 1.2e-15 (volumes of B) | yes |
| R1 RA, 60 iterations each | 1e-12; equal | U 9.8e-15, p 7.7e-15, T 8.5e-15; 60 and 60 | yes |
| R1 RB, 20 steps each | 1e-12; equal | U 1.4e-15, p 3.7e-15, T 1.1e-15; 20 and 20 | yes |
| Z1 (corrected, amendment 1) | equal | equal: 136 cells, 48 faces of which 4 on the cut patch, two node sets; sets inside the block dropped | yes |
| K1 refusals | as stated | 16 refused at the path with the zone or table named, 3 accepted | yes |
| K2, K3 | as stated | `simplec`, `piso`, compressible refused at `boundaries.block`, set up with it; the source refused at `sources.p.cell_zone` | yes |
| V1 (corrected, amendments 1 and 2), V2, V3 (amendment 2) | as stated | as stated; the porous source gives VC220 | yes |
| H1, the held row applied for this run only | as stated | role `excluded` in both replies; VC260 with both paths; the `derive_by` unit test passes in the committed code | yes |
| D1 (corrected, amendment 1), D7e | equal; pass | equal; `case_hashes_w48u`, `w48v_case_hashes` pass; 0 and 1 violations | yes |
| BH | pass | pass, unedited | yes |
| S1 | 1 added, 0 removed | 1 added, 0 removed (1036 to 1037 case keys) | yes |
| X1, 21 files with BH and the hash tables | pass | pass (with the new tests: 146 passed, 0 failed, 15 ignored) | yes |
| X2, 15 files | pass | pass (with the new tests: 102 passed, 0 failed, 18 ignored) after amendment 2 | yes |
| X3 | pass | `--lib` 297 passed, 0 failed; `docs_site` 2 passed; Studio unit specs that name the inventory: 107 passed | yes |
| NC | a difference each | both differ in topology or points and in geometry | yes |

**First runs that did not pass.** D1, Z1 and V1 failed through their set-ups (amendment 1) and are kept ignored. X2 failed in three existing
tests with the registered switch of the registry entry, which was wrong; the entry was changed, not the tests (amendment 2). MU1
survived, because no registered mesh tested the owner of a shared cell; mesh F was added (amendment 3).

**Mutations.** MU1 survived the registered tests, caught by T1f. MU2 caught by T1, Z1, R1, NC, K1 and K2; MU3 by K1 (`bar`) and T1; MU4 by K1 (three
rows); MU5 by K2 (three rows; the compressible one was accepted without a word); MU6 by K1; MU7 by V1. Committed: MU1.

**Additive golden edit.** `apps/studio-web/capabilities/inventory.json` gains `{"id":"case:mesh.exclude.zones","kind":"case_key","source":"settings.schema","type":"array"}`
and its two counts go up by one; `docs/studio-coverage.md` is generated with it. Commit be56e75a5 holds only these two files.

**Held.** The row of `ROLE_FEATURES` in `crates/rcfd-api/src/validate_case/participation.rs`. Until it is in, both replies show the excluded
zone with its state `excluded` and without a role, and a solid on the excluded zone gives the error of the missing zone but no VC260. The edit:
`pub const ROLE_FEATURES: [(&str, &str); 4]` with `("excluded_zones", "excluded")` after `cht_solids`; in `e2_every_role_feature_is_in_the_registry` (line 410)
`(2, 1)` becomes `(3, 1)`; the `#[ignore]` of `h1_the_zone_has_the_role_excluded` goes.

**Deviations.** Besides the amendments: the Studio specs ran on a copy of commit 3667f6e59 in the scratch folder with its own `npm ci`, and the
packaged-shell tests (`npm test` whole) were not run; the later commits change no file of the Studio, and the inventory generated from the
final build equals the committed one. The registry entry says `partial`, as the item was open when it was written; the lead can set
`done` at the merge. F-1046 and F-1067 work on the sliding files: the key is refused with `[mesh.sliding]` and `dynamic_mesh.enabled` and was
not tried there.

**Clippy, fmt, patches.** `rustfmt --check` of the four crates: 0 differences. Clippy of the four crates, all targets, `-D warnings`: 0. `git apply
--check`: 373 of 373.

Size (actual): done; 0; 0; 1; about 1000000

(The bytes read are an estimate. Three amendments, no further registration.)

**Decision: done**, by the registered rule: every row is met, three of them as amended before their corrected runs. The held row is outside the
acceptance, as registered. The hosted gate is started after this addendum and its result is the lead's to read.

## Open questions for the maintainer

1. The held role row. (a) Apply the edit above, which changes the count `(2, 1)` of one existing unit test to `(3, 1)`; (b) leave the zone with its
   state `excluded` and without the role. Recommended: (a); the test counts the rows of a table that ADR 1276 made to grow, and H1 has passed
   with it.

## For the lead: roadmap entries

Status: done.

> ADR 1281, 2026-12-22, done: the optional table [mesh.exclude] zones removes the cells of the named cell zones from the flow mesh before the run and makes the cut faces a wall patch named after the zone, refused at boundaries.<zone> without its condition; on six meshes the reduced box equals the box built without the zone (0 topology differences, geometry within 1.2e-15) and two runs agree within 9.8e-15 (limit 1e-12); a zone that empties, splits or half-removes a periodic pair of the mesh is refused at mesh.exclude.zones, as is the key with mesh.sliding, mesh.overset, mesh.adapt, dynamic_mesh or cosim; baseline_hashes and the hash tables unedited; 7 of 7 mutations caught, one of them only after amendment 3 added a mesh whose shared cells have cut faces. The role row excluded of ROLE_FEATURES is held, because the unit test e2_every_role_feature_is_in_the_registry counts the rows; it was checked once and works.

Follow-ups: none.

## Note of the lead (2026-12-22): done, the role row held

The item is **done**: no limit moved, amendment 1 corrected three set-ups before their corrected run, amendment 2 changed the
entry and not the existing tests, amendment 3 added a check that is stricter, and no library line changed after 3ff26d295.
The registry entry says `done` from this commit. The role row `("excluded_zones", "excluded")` stays out: it needs the assert
of `e2_every_role_feature_is_in_the_registry` (`participation.rs`, ADR 1276) changed from (2, 1) to (3, 1), which waits for the
maintainer's word. The key together with `[mesh.sliding]` is refused, so F-1046 and F-1067 are not combined with it.

## Note of the lead (2026-12-22): the example in the documentation

The joint gate of the fourth batch (run 50957540796, shard 4) failed `c8_e2`, `c9b_e3` (`build_mesh_f1088.rs`) and `c7c_e1`
(`build_mesh_same_transform_f1088.rs`): these tests build every TOML block of `docs/` whose mesh is the generated cavity, and the
example of `[mesh.exclude]` in `docs/case-schema.md`, without a `[mesh]` table, was read as the default cavity, which has no zone
`hub`. The refusal is right. The example now names a mesh file, as its text describes; no library line and no test changed.
