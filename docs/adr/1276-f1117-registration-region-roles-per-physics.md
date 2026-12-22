# ADR 1276: F-1117 registration: the role of every region per physics, derived from the features attached

Status: **REGISTERED 2026-12-21, written before any code of F-1117 and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1117-region-roles.md` ([the brief](briefs/f1117-region-roles.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1117-region-roles`, base
6079d6da64cb4bb90ad5e843ac7b9a5025a47156, worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1117-region-roles`, scratch
folder `E:/projects/cfd/w49i-work/f1117-region-roles-scratch`. The part is the whole item.

Size (agent): done; 0; 0; 1; 700000

(Expected done; no further registration; no test over two minutes; one question, the tool descriptions; about 700 000 bytes
read.)

## The acceptance (F-1117, `docs/roadmap.json`)

> Every limit not stated here is registered in the ADR before the run. A function and the inspect_mesh and validate_case
> replies give each region of a case's mesh its role per physics, derived from the features that name it and never stored
> twice: flow cell regions fluid by default, solid where a solids entry names the zone, porous where a porous source does,
> excluded where the exclusion key of cfd-excluded-region does; solid sets deformable by default, rigid where a rigid set
> covers the region, excluded or load-only by the keys of their items; a region with two roles in one physics (solid and
> porous, rigid and excluded) is an error with both paths; on seeded cases every role equals the expected one; nothing is
> written and no run changes. Defaults keep their bits: a case, mesh or call that does not use the new capability gives the
> bytes it gave before, and baseline_hashes.rs and the case and mesh hash tables pass unedited.

## What was read

AGENTS.md, the rules and the brief, whole; F-1116 to F-1118 in `docs/roadmap.json`; ADR 0942 A5 to A8 and its questions 7
to 9; ADRs 1261 and 1272 whole. The code: `validate_case.rs`, `validate_case/setup_graph.rs`,
`validate_case/feature_rules.rs` and `feature_catalogue.rs` whole; the switches and attachments of
`rules/feature_registry.json`; `rcfd-workspace/src/inventory.rs` (the reply, the pages, `inspect_mesh`); `solid_case.rs`
(`mesh`, `set_names`, `build`, the rigid sets); the zone keys of `schema.rs`, `cht.rs`, `sources.rs`. The tests
`setup_graph_f1076.rs`, `inspect_mesh_f1023.rs`, and the recorders of F-1089 and F-1158. No published source is needed: the
item adds no numerical method. No vendor document was read. Nothing was built or run.

**Keys that do not exist.** No exclusion key and no load-only key is in either schema or in the registry, and no key other
than `rigid_sets` makes a region rigid. They belong to F-1119 (`cfd-excluded-region`), F-1120 (`fea-excluded-region`), F-1121
(`fea-rigid-region`) and F-1122 (`fea-load-only-region`), all todo, and all of them depend on this item. By the brief no key
is added here: the roles `excluded` and `load_only` are **held with those items**. What this item owes them is a rule table in
which such a key is one row; row E1 tests that on rows made for the test.

## Design

One new module `crates/rcfd-api/src/validate_case/participation.rs` (the name `region_roles` is taken by the suggestions of
F-1022 in `rcfd-io`). It opens no file and stores nothing.

- **D1, the table.** Three rows, each a feature of the registry and the role it gives: `cht_solids` solid, `porous` porous
  (flow), `rigid_sets` rigid (solid). The path that names the region, the kinds it takes and the switch's variant
  (`sources.<n>.type = "porous"`) are read from the registry's attachments and not written again. The physics is the
  registry's `case`. The defaults are `fluid` and `deformable`.
- **D2, the function** `derive(settings, mesh)`, `mesh` a flow mesh or a solid mesh with its sets. For each region it collects
  the pairs (role, path) of the entries that attach to it. An entry attaches by name when the attachment takes the
  region's kind (the reading of VC200, `references`: an entry whose `zone` is not `cell_zone` names no region). An attachment
  that takes a **node set** attaches, on a solid mesh, to every set whose nodes all lie in that one node set: "rigid where a
  rigid set covers the region". The nodes of an element set are those of its elements, of a surface set those of its faces.
  Two rigid sets that cover a region only together do not make it rigid, since each has its own reference point and motion.
  An empty set is covered by nothing.
- **D3, the answer** of a region: its default role with no pair; the role when all pairs agree; `conflict` when two pairs
  have different roles. A patch, a face zone and a node set of a flow mesh hold no cells, so they have no role in the flow:
  `null`. A solid set of any kind has a role, as the acceptance says "solid sets".
- **D4, `validate_case`.** Every region node of `setup_graph` with state `mesh` gains `roles`, an object with the physics as
  key: `{"flow": "porous"}`, `{"solid": "rigid"}`. This is the place that cannot push a page over: the graph takes only what the
  budget has left and is cut or `null` otherwise (ADR 1261, "The page"). `Report` gets no new field, because an existing
  test builds it as a literal. A solid case whose node sets cannot be made (VS110 says why) has no `roles`.
- **D5, the error.** One diagnostic of severity error, code **VC260**, check `roles`, per region in conflict: `path` the
  first path, `region`, `roles` (the distinct roles) and `paths` (every path, in the order of the table and then of the
  names). It comes after the topology diagnostics of the case and before those of the rotor rules and the feature rules.
- **D6, `inspect_mesh` with `case`.** Every region gains `roles`, and a region in conflict also `role_error` {`roles`,
  `paths`, `message`}. The field is in the region before the page is cut, so the page counts it and every region has its role
  on the page that lists it. A page that the byte budget ends (not `limit`) can therefore end some regions earlier. With
  `path` there is no case, no role, and the bytes of today.
- **D7, `inspect_mesh` with a solid case.** It is refused today, since the file is read as a flow case. The acceptance says
  "a case's mesh", so a file with `materials` (the test of `validate_case`) gives `solid` {`nodes`, `elements`, `blocks`} and
  its sets as regions {`entity`, `name`, `size`, `roles`}, `entity` being `node_set`, `element_set` or `surface_set`. These are
  the kinds of the graph's nodes, which the existing test G3 of F-1076 compares with this reply; the `solid_set` of a mesh by
  `path` stays. The mesh file is confined to the project as `validate_case` does it.
- **D8, `SolidCase::mesh_with_sets`.** The first part of `SolidCase::build` (read, map, add the case's node sets) becomes a
  function of its own that `build` calls. No statement changes.

Choices taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation): D3's `null`, D6's place in
the region, D7's extension. None changes a default, a golden or the scope. A role is by name (the acceptance: "names the
zone"): a solid or a porous source by `all`, `box` or `register` names no region and gives none.

## The cases

Mesh Z: a native file, the box of 12 x 2 x 2 cells on 0.6 x 0.2 x 0.2, cell zones `a` (x < 0.2), `b` (to 0.4), `c` (the
rest) and `ab` (a and b together), face zone `mid`. "Fluid" below is every cell zone not named. The flow cases are steady,
`simple`, with a prescribed flow and energy where there is a solid.

| Case | Features | Expected roles of the cell zones |
| --- | --- | --- |
| r01 | none | all fluid |
| r02 | `solids.s` on `b` | b solid; a, c, ab fluid |
| r03 | `sources.p` porous on `c` | c porous; the others fluid |
| r04 | `solids.s` on `b`, `sources.p` porous on `c` | b solid, c porous; a, ab fluid |
| r05 | `solids.s` on `b`, `sources.p` porous on `b` | b conflict: `solids.s.cell_zone`, `sources.p.cell_zone`; the others fluid |
| r06 | sources `acceleration` on `a`, `rotating_frame` on `b`, a zone source on `c` | all fluid |
| r07 | `sources.p` porous with `zone = "all"` and `cell_zone = "b"` left in | all fluid |
| r08 | `sources.p` porous on `bb` (not in the mesh) | all fluid; `bb` a node of state `missing` or none, without `roles` |
| r09 | `sources.p` and `sources.q` porous on `c` | c porous, no conflict |
| r10 | the cavity of the test helpers | no cell zone |
| r11 | `solids.s`, `sources.p` and `sources.q` porous, all on `b` | b conflict with three paths |
| r12 | F-1116's `f05` (`solids.s1` on `rotor`; refused by its semantics) | rotor solid, stator fluid |

In every flow case each patch and face zone has `null`.

Mesh T: a Gmsh file written out in the test, two hexahedra [0, 1] and [1, 2] in x on the unit square, volumes `core` and
`tip`, surfaces `root` (x = 0) and `end` (x = 2). Box B: the solid box generator, `hex8`, [2, 1, 1] with [4, 1, 1] elements.

| Case | Rigid sets | Expected: rigid; every other set of the mesh deformable |
| --- | --- | --- |
| s01 | none, F-1032's `s00` | none |
| s02 | `end` on B's `xmax` | node set and surface set `xmax` |
| s03 | `r` on T, a node set `tipn` by box x >= 0.9 | node sets `tipn`, `end`; element set `tip`; surface set `end` |
| s04 | `r` on T, the node set `whole` by a box over everything | every set |
| s05 | `l` on T's x <= 0.1 (`left`) and `r` on T's x >= 0.9 (`tipn`), which together hold every node | node sets `left`, `root`, `tipn`, `end`; element set `tip`; surface sets `root`, `end`. Not `core`, not a set `all` |
| s06 | as s05 with `r` on `end` | node sets `left`, `root`, `end`; surface sets `root`, `end`. No element set |
| s07 | `r` on a set the mesh does not have | none; VS110 as today |
| s08 | a node set whose box holds no node | no `roles`; `inspect_mesh` refuses the case with the diagnostic of VS110 |

The sets a mesh has are taken from `SolidCase::set_names`, not from the replies.

Mesh W: 400 cells in a row, each a cell zone of its own with a name of 60 characters; `sources.p` porous on one, `q` on
the last.

## Checks

Kinds by rule 14. The tests are `crates/rcfd-mcp/tests/region_roles_f1117.rs`, which calls the tools in process, and unit
tests in the new module.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| R1 `validate_case`, r01 to r12 and s01 to s08: `roles` of every region node of state `mesh` against the tables, written out in the test | 0 differences, every region has the field (s08: none has) | acceptance ("on seeded cases every role equals the expected one") | 0 | exact | code verification |
| R2 `inspect_mesh` on every case it takes (all but r08, r12, s08): the same; and equal to `validate_case`'s role of the same region | 0 differences | acceptance ("the inspect_mesh and validate_case replies") | 0 | exact | code verification |
| R3 VC260: exactly one on r05 and on r11, none on the others; its severity, region, `path`, `roles` and `paths`; `role_error` of `inspect_mesh` with the same roles and paths on that region only | as the tables | acceptance ("an error with both paths") | equal | exact | code verification |
| E1 unit test: rows for keys that do not exist, `excluded` by a cell zone, `excluded` and `load_only` by an element set. The role is given; solid with excluded and rigid (by cover) with excluded are conflicts with both paths | as stated | acceptance (excluded, load-only; "rigid and excluded"); held with F-1119 to F-1122 | equal | exact | code verification |
| E2 unit test: every row of the table names a feature of the registry with an attachment | every row | brief ("derive the roles from the feature registry's attachments") | 3 of 3 | exact | code verification |
| U1 `validate_case`, every page at the default limit and at 500, base and head: the cases of F-1076's recorder and of this item, `roles` removed. Pages of r05 and r11 are compared without VC260 and the counts it raises | equal JSON; the graph equal where neither side is cut | acceptance ("gives the bytes it gave before"); tolerances row 1 | equal | exact | unchanged default output |
| U2 `inspect_mesh` with `path` on every mesh of the test and F-1022's four, base and head | equal bytes | as U1 | equal | exact | unchanged default output |
| U3 `inspect_mesh` with a flow `case`, base and head, `roles` and `role_error` removed: this item's cases, those of F-1076 and of the example projects | equal JSON; for mesh W the joined regions equal | as U1 | equal | exact | unchanged default output |
| P1 mesh W: every page of `inspect_mesh` at limits 100 and 500 and of `validate_case` at 200 and 500 | `inspect_mesh` at most 36 000 bytes, `validate_case` under 36 000; `inspect_mesh` gives all 400 zones a role, two porous | ADR 0938 (budget); ADR 1007 D10, ADR 1261 P2 | 36 000; 35 999 | 1 | code verification |
| W1 the project folder before and after every call | no file changed, added or removed | acceptance ("nothing is written") | 0 | exact | unchanged default output |
| T1 `tool_list_f275`, `tool_list_adr0730`, `project_list_f270`, `inspect_mesh_list_f1023`, `golden_every_tool_f1001`, `doc_counts_f1021`, unedited; `crates/rcfd-mcp/tests/golden` against the base | pass; no difference | rule 3 | pass | exact | unchanged default output |
| X1 rcfd-mcp, unedited: `setup_graph_f1076`, `validate_case_corrected_f1032`, `validate_case_f1032`, `validate_case_feature_rules_f1116`, `rotor_rules_f1033`, `inspect_mesh_f1023`, `inspect_mesh_recipe_f1089`, `inspect_mesh_families_f1158`, `define_region_f1027` | pass | the brief; rules 3 and 7 | pass | exact | unchanged default output |
| X2 rcfd-api, unedited: `validate_case_mesh_topology_f1079`, `..._corrected_f1079`, `..._landing_f1079`, `solid_rigid_modes_f1080`, `analysis_setup_f1123`, `rules_w19c`, `feature_registry_f1112`, `feature_registry_f1113`, `feature_registry_f1230`, `si_solid_case`, `si_solid_case_default_bits`, `si_solid_case_dynamic`, `si_solid_case_dynamic_default_bits`, `solid_node_set_selectors_f1028`, `solid_node_set_box_default_f1028`, `set_inertia_f1068` (D8); rcfd-workspace: `calculix_import_f1037`, `cgns_import_f1232`, `exodus_import_f1036`, `import_units_f1024`, `build_mesh_solid_f1097`; `--lib` of rcfd-api, rcfd-mcp and rcfd-workspace; `docs_site` of rcfd-cli | pass | rules 3 and 7 | pass | exact | unchanged default output |
| BH `baseline_hashes`, unedited | pass | acceptance | pass | exact | unchanged default output |
| NC the comparison of R1 on a reply with one role changed, one `roles` removed and one region removed | a difference each | tolerances (negative control) | 1, 1, 1 | exact | code verification |

U1 to U3 are made by an ignored recorder of the new test file (and F-1076's own recorder), run once on the base's library
code, before any of the design is written, and once on the head's, and compared by a script in the scratch folder. The
known gap of the ignored records D1 of F-1089 and F-1158: they compare `inspect_mesh` on a case byte for byte with a base
record made by hand; they are not run by the suite and are not edited.

Mutations (rule 16), each on the worktree and the file restored after it. MU1 is committed as
`crates/rcfd-mcp/tests/region_roles_f1117.mutation.patch`.

- MU1 the variant of the switch is not read, so any source on a zone makes it porous: R1 (r06) expected.
- MU2 a region with one node in the rigid set is covered: R1 (s02, s03) expected.
- MU3 the nodes of all rigid sets are put together before the cover test: R1 (s05) expected.
- MU4 a region with two roles takes the first: R1 and R3 (r05, r11) expected.
- MU5 the entries are read whatever their `zone`: R1 (r07) expected.
- MU6 `roles` are added to `inspect_mesh` after the page is cut: P1 expected.
- MU7 a call with `path` gets default roles: U2's part in the test (no `roles` on a path) expected.

## Decision rule

Done when every row is met. Partial when any row misses or is not run; the miss is kept as an ignored `*_known_miss` test
with its limit and diagnosed. The clauses "excluded" and "load-only" of the acceptance are read as the acceptance words them,
"by the keys of their items": this item is done without those keys if E1 is met, and the report says so in plain words. The
hosted gate is started once at the end and its result is the lead's to read.

## What is not covered

The roles `excluded` and `load_only` on a real case (F-1119 to F-1122). Any check of participation (F-1118). Solids and
porous sources given by box, register or the whole mesh, and zones that overlap in cells but have different names (r02's `ab`
stays fluid). The regions of a set-up file's two cases together: each tool takes one case. In `validate_case` a graph that is
cut or `null` leaves out the roles of the regions it leaves out; `inspect_mesh` gives all of them, page by page.

## Addendum 1: U1 was missed on two cases by its comparison; the corrected comparison (2026-12-21)

Written after the first run of the new test file, of U1 to U3's recorder on both sides and of their comparison, at 124814b6e
(and one `&` that clippy refuses in the test file), and before any mutation and any corrected run.

**U1 was missed as registered** in 6 of its 488 head pages: the three pages at `limit` 500 of r05 and of r11. Everything
else of U1 is equal, and so are U2 and U3.

Diagnosis: a defect of the set-up of the comparison, not of the code. r05 and r11 are the two cases with the new error. The
diagnostics stand on every page and count against its 36 000 bytes, so with one more of them the first page ends after 459
(r05) and 458 (r11) spec entries and not after 464; the later pages begin earlier and hold the same entries. The row takes
VC260 and its counts out of a page and then asks for equal pages, which cannot hold on a page that the byte budget ends.
Neither case is one that "does not use the new capability".

Correction, for r05 and r11 only, as U3 registers for mesh W: the spec entries joined over the pages are equal, and each page
without `spec`, `offset`, `next_offset`, VC260 and the counts it raises equals the base's first page without them. The
limit stays "equal". At the default limit, where `limit` and not the budget ends a page, the comparison stays page by page.
The library code is not changed. The first comparison's script and output stay in the scratch folder.

The corrected run: the recorder on the head and the corrected comparison, once. The decision rule applies to it, and the miss
is reported beside it. By "Status by the registered rule" of [the lead's process](../process/lead-process.md) an item whose
amendment only corrected a defective set-up may be done.

## Addendum 2: the same reply from fewer changed lines, so that F-1158's mutation patch applies (2026-12-21)

Written after the corrected comparison of addendum 1 (r05 and r11: 1067 and 1096 joined spec entries, equal; nothing else
differs) and after the seven mutations, all caught.

The check of the brief that every tracked `*.mutation.patch` applies failed for one of 372:
`inspect_mesh_families_f1158.mutation.patch`, whose context lines in `inspect_mesh` (`rcfd-workspace/src/inventory.rs`) the
code of D6 and D7 had rewritten. The patch belongs to another item and is not edited. The code is arranged so that those
lines are the old ones: a solid case goes through the same arm as a native solid file, and its entities and the roles are set
a few lines later, before the page is cut. No reply is meant to change, and no check or limit does. Every row that calls
`inspect_mesh` is run again on this code (R1 to R3, P1, W1, NC, U1 to U3 with addendum 1's comparison, T1, X1, the
rcfd-workspace files of X2), and the mutations MU6 and MU7, which are in this file. The rows of rcfd-api alone (E1, E2, the rest
of X2, BH) and MU1 to MU5 do not depend on it and are not repeated.

## Addendum 3: results (2026-12-21)

Library code as of e689d73d7, release profile. rcfd-api did not change after 124814b6e.

| check | limit | measured | met |
|---|---|---|---|
| R1 | 0 differences | 0 on 20 cases, 209 regions | yes |
| R2 | 0 differences | 0 on 18 cases; r12 and s08 refused as the table says | yes |
| R3 | as the tables | one VC260 on r05 and on r11 with every path, none elsewhere; `role_error` equal | yes |
| E1, E2 | as stated | pass | yes |
| U1 | equal | first comparison: **6 of 488 pages differ** (r05 and r11 at 500); by addendum 1: joined spec of 1067 and 1096 entries equal, 0 pages differ | missed as registered, met as amended |
| U2 | equal bytes | 78 replies, 0 differ | yes |
| U3 | equal; W joined | 168 pages, 0 differ; W joined equal, 34 pages and not 33 at both limits | yes |
| P1 | 36 000; under 36 000 | `inspect_mesh` 35 971; `validate_case` 35 996 on W, 35 998 over all recorded pages; 400 zones, two porous | yes |
| W1 | 0 files | 0, 0, 0 | yes |
| T1 | pass; no difference | pass; the goldens' diff is empty | yes |
| X1, X2 | pass | pass | yes |
| BH | pass | 3 passed, unedited | yes |
| NC | a difference each | 1, 1, 1 | yes |

**Graphs that are cut.** U1 compares a graph only where neither side is cut; 72 of the recorded graph pages were left out for that
reason. The roles take bytes from what the graph has left, so a cut graph can hold fewer nodes than before. In F-1076's own
356 pages every other field is equal and 8 pages hold one node fewer: the seeds b04, b05, b06 and g16, whose graphs were cut
before, and the first page at `limit` 500 of the four `wind-tunnel-naca0012` cases, **whose graph was whole before (3
nodes) and is now cut to 2 with `omitted` 1**. In this item's recording the same happens on the second page at 500 of r05, r06,
r07 and r11 (11, 12, 11 and 11 nodes, now 6, 10, 8 and 6). At the default limit no graph that was whole is cut. The
registration allows it (D4); a reader who needs every role takes `inspect_mesh`.

**New replies of `inspect_mesh`.** Thirteen solid cases (26 replies) that it refused are taken now (D7). s08 stays refused, with the
solid reader's diagnostic in place of "unknown setting 'constraints'".

**Mutations**, each on the worktree with the file restored: MU1 r06 (R1, R2); MU2 s02, s03, s05, s06 (R1, R2); MU3 s05 (R1,
R2); MU4 r05, r11 (R1, R2, R3); MU5 r07 (R1, R2); MU6 P1 (a page of 36 141 bytes); MU7 U2's test. 7 of 7 caught where
expected. MU6 and MU7 were run again on the code of addendum 2: caught the same. MU1 is the committed patch.

**Other checks.** `fmt_check.py` and clippy with `-D warnings` for the three crates: clean. All 372 tracked mutation patches
apply; F-1158's was applied and its test failed as it must. `process_report.py --check`: one failure, `docs/adr/index.md` is
not current, which is the lead's file.

**Deviations.**

- The base was recorded twice before any library edit: the text of r02, r04, r05 and r11 lacked `density` and
  `specific_heat` of the solid, so `inspect_mesh` refused them. No check had been run.
- R1 to R3, P1, W1, NC and the recording ran on 124814b6e first and again for addenda 1 and 2. No limit changed.
- Clippy failed once, on a needless `&` in the new test file.

**Not run.** The hosted gate's result (started once, the lead reads it). The ignored records of F-1089 and F-1158 that compare
`inspect_mesh` of a case with hand-made base records; `roles` would make them differ. They are not part of the suite and are
not edited.

Size (agent), actual: done; 0; 0; 1; 700000 (the bytes read are an estimate, not a count).

**Decision: done**, by the registered rule as amended by addendum 1. Every row is met; U1's miss came from its comparison,
the correction was committed before the corrected run and no limit moved. The roles `excluded` and `load_only` are **held with
F-1119, F-1120, F-1121 and F-1122**: no key for them exists, and E1 shows that each key will be one row of the table.

## Open questions for the maintainer

1. The descriptions of `validate_case` and `inspect_mesh` in the tools list do not mention `roles`, VC260 or that a solid case is
   taken. Saying so changes an entry of the golden, which is not an additive edit. (a) One sentence in each description,
   recorded together with the same question of F-1076; (b) leave it to `docs/mcp-tools.md`, which says it. Recommended: (a).

## For the lead: roadmap entries

Status: done.

> ADR 1276, 2026-12-21, done: one function (rcfd-api validate_case/participation.rs) derives each region's role per physics from the feature registry's attachments; validate_case gives it on the region nodes of setup_graph and inspect_mesh on every region, and inspect_mesh now takes solid cases; 0 differences on 20 seeded cases (209 regions); two roles in one physics are the error VC260 with every path; nothing is written; baseline_hashes and the tools-list golden unedited; 7 of 7 mutations caught. U1 missed once on 6 of 488 pages because its comparison did not allow for pages that end earlier with one more diagnostic, met by the amended comparison (addendum 1). The roles excluded and load-only are held with F-1119 to F-1122, whose keys do not exist yet; a graph already near the page budget can hold one node fewer.

Follow-ups: none.
