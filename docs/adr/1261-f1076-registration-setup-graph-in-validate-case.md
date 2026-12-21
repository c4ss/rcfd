# ADR 1261: F-1076 registration: the set-up graph in the reply of validate_case

Status: **REGISTERED 2026-12-21, written before any code of F-1076 and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1076-setup-graph.md` ([the brief](briefs/f1076-setup-graph.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1076-setup-graph`, base
9a7278cef76c457907e84dd1fe9288334e0b5f79, worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1076-setup-graph`, scratch
folder `E:/projects/cfd/w49i-work/f1076-setup-graph-scratch`. The part is the whole item.

Size (agent): done; 0; 0; 1; 600000

(Expected done; no further registration; no test over two minutes; one question, whether the tool's description may name
the field, see "The tool list"; about 600 000 bytes read.)

## The acceptance (F-1076, `docs/roadmap.json`)

> Every limit not stated here is registered in the ADR before the run. validate_case (F-1032) gains an additive field
> setup_graph: nodes for the regions of the inventory (F-1023), motions, DOFs, connectors, techniques, interface and
> periodic pairs, coupling surfaces and a linked solid case, and edges labelled moves, drives, loads, joins and couples
> (ADR 0941, data model); on the seeded cases of the motion items each expected node and edge is present and no other; a
> case without motions returns the graph of its regions and pairs; the existing fields of the reply keep their values;
> nothing is written. The tools-list golden changes only by added entries or fields; that golden edit is additive and
> needs the maintainer's approval.

## What was read

AGENTS.md, the rules and the brief, whole; the entries of F-1023, F-1032 and F-1069 to F-1080 in `docs/roadmap.json`; ADR
0941 (decisions, data model, MCP surface, diagnostic catalogue); ADR 1241 whole. The code: `validate_case.rs` whole,
`motions.rs` and `mesh_interfaces.rs` whole, `periodic_pairs.rs` (its table), `sim/sliding.rs` (the schema, the checks,
`new_sliding`), `sim.rs` (`build_mesh` and the generators that join two blocks), `dynmesh.rs` and `mixing_run.rs` (the
schemas), `cosim_case.rs` (the schema), `rcfd-workspace/src/inventory.rs` (`inventory`, `inspect_case`), `rcfd-mcp/src/
project.rs` (the tool). The tests `motions_connectors_f1069.rs`, `validate_case_corrected_f1032.rs`, and the case texts of
`mixing_plane_run.rs`, `strong_coupling_case_f350.rs` and `solid_cases_si/cyclic_ring.toml`. No published source is
needed: the item adds no numerical method. No vendor document was read. Nothing was built or run.

## Design

One new module `crates/rcfd-api/src/validate_case/setup_graph.rs`. It reads the resolved settings and the mesh that
`validate_case` has already built, and opens no file. `Report` gains the field `setup_graph` (the whole graph, for the
rules of F-1077 and F-1078), and `page` calls one function that adds the field to the finished reply.

`setup_graph` is `{"nodes": [...], "edges": [...]}`. A node is `{id, type, name, ...}`, an edge `{from, to, role, path}`,
`from` and `to` node ids and `path` the settings key that says so (`mesh` where the mesh itself does).

### Nodes

| `type` | `id` | one for | further fields |
| --- | --- | --- | --- |
| `region` | `<kind>:<name>`, kind `patch`, `cell_zone`, `face_zone`, `node_set` (flow), `node_set`, `element_set`, `surface_set` (solid) | every region of the mesh, as `inspect_mesh` lists them, and every region an edge names | `kind`, `state` |
| `motion` | `motion:<name>` | every entry of `motions`, and a name a technique gives that has no entry | `kind`: `fixed`, `prescribed`, `solved`, or `missing`; `path` |
| `dof` | `dof:<motion>.<dof>` | every DOF of a prescribed or solved motion (`dofs`, empty = `rotation`; a fixed motion has none), and an end a connector names that does not exist | `kind`: `prescribed`, `solved` or `missing`; `path` |
| `connector` | `connector:<name>` | every entry of `connectors` | `kind` (its `type`), `ground` (whether `b` is ground), `path` |
| `technique` | `technique:<path>` | `mesh.sliding` when written, `mesh.overset` when written, `dynamic_mesh` when enabled, each `sources.<n>` of type `mrf` or `rotating_frame` | `kind`: `sliding`, `overset`, `dynamic_mesh`, `mrf`, `rotating_frame`; a source also its `zone`; `path` |
| `pair` | `pair:<path>`; `pair:<a>+<b>` (names in order) for a pair only the mesh has | each `mesh.interfaces.<n>` and `mesh.periodic_pairs.<n>`; `mesh.generator` for a generator that joins two blocks (`channel_2d_interface`, `annulus_3d_interface`, the two `*_cylindrical_interface`, and `box_2d` under `[mesh.sliding]`); `mixing_plane` when enabled; every other cyclic patch pair of the mesh; the solid case's `cyclic` | `kind`: `interface`, `periodic` or `mixing_plane`; `path` |
| `coupling_surface` | `coupling_surface:cosim` | the co-simulation wall of `[cosim]` | `path` |
| `solid_case` | `solid_case:<file>` | each solid case that an `inertia_from` names | `path` |

A region's `state` is `mesh` (the built mesh has it), `joined` (a patch that an interface pair's join has consumed, so the
built mesh no longer has it), `run` (the zone `rotor` that the planar slider makes when the run is built), `missing`
(named by the case, not in the mesh) or `unknown` (named by the case, no mesh was built).

### Edges

| `role` | from, to | when |
| --- | --- | --- |
| `drives` | DOF, its motion | always: the DOF gives the motion its pose |
| `drives` | motion, technique | the technique names the motion: `mesh.sliding.motion`; also `dynamic_mesh.region_motion` and `sources.<n>.motion`, the keys ADR 0941 gives F-1070 and F-1071, read when the settings hold them |
| `drives` | DOF, connector | a controller measures it (`measured`, or a `<motion>.<dof>.position` or `.speed` of a DOF of the case in `expression`) |
| `moves` | motion, cell zone | `motions.<n>.region` |
| `moves` | technique, region | the rotor zone of the sliding pair; the cell zone of a source with `zone = "cell_zone"`; each of `dynamic_mesh.moving_patches` |
| `loads` | connector, DOF | `a`, and `b` unless ground |
| `loads` | patch, DOF | each of a solved motion's `force_patches`; when empty and the sliding technique names the motion, the rotor walls: the patches, not cyclic, with a face of the rotor zone and `velocity = "fixed"` of value 0, less the radial inlet (the rule of `new_sliding`, ADR 0637 D4, ADR 1155 D2) |
| `loads` | patch, technique | `dynamic_mesh.motion = "six_dof"`: `six_dof.force_patches`, or `moving_patches` when empty (the body is not a motion of the case until F-1070) |
| `joins` | pair, region | its two patches (surface sets for the solid `cyclic`); the rotor zone of an interface pair; the zone `rotor` of a generator that makes one |
| `joins` | technique, pair | the pair the sliding technique joins again every step |
| `couples` | coupling surface, patch | `cosim.patch` |
| `couples` | solid case, motion | `motions.<n>.inertia_from` |

Order: motions, DOFs, connectors, techniques, pairs, coupling surfaces, solid cases, then the regions that have an edge,
then the others; edges in the order of their `from` node. No node and no edge is given twice.

Choices taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation); none changes a default, a
golden or the scope:

1. A technique is a node whether or not it names a motion. The keys of today (`angular_velocity`, `moving_patches`) stay
   beside the model (ADR 0941 D3), and MO003 and CP004 are rules over what moves a region. A case with neither a motion
   nor a technique returns its regions and pairs, which is the acceptance's clause.
2. Ground is a field of the connector and no node, since ADR 0941's list of nodes has none.
3. A name that leads nowhere gives a node of state or kind `missing`, so that MO002 and MO004 find it in the graph.
4. The coupling pairs of an analysis set-up file (`*.setup.toml`, ADR 1079) are not in a flow or solid case, and
   `validate_case` is given one case, so they are not in the graph.
5. A flow or solid case that does not read has the empty graph.

### The page

The existing fields are computed as before and the graph takes what the budget (36 000 bytes, ADR 1007 D10) has left, on
every page as the diagnostics are. When the whole graph does not fit, nodes are left out from the end of the order above
(regions without an edge first) with the edges of a node left out, and `omitted: {nodes, edges}` counts them. When not even
that fits the field is `null`. `page` reserves 32 bytes, and `,"setup_graph":null` has 19, so this never passes the budget.
A smaller `limit` gives the graph more room.

### The tool list

The tool's description would name the new field, but a changed description changes an entry of
`tools_list_project_f270.json`, and the acceptance allows added entries or fields only. So the description and the golden
stay as they are, the field is described in `docs/mcp-tools.md`, and the sentence for the description is an open question.

## The cases

Base texts: ADR 1241's case text (`motions_connectors_f1069.rs`), its annulus `144 x 16` against `120 x 8`, its sector of
60 degrees and its file of two blocks. K below is, for a solved motion `rotor` on a generator's pair, the nodes
`motion:rotor` (solved), `dof:rotor.rotation` (solved), `technique:mesh.sliding`, `pair:mesh.generator` (interface) and
the edges: DOF drives motion; motion drives technique; motion moves `cell_zone:rotor`; technique moves `cell_zone:rotor`;
technique joins pair; pair joins `cell_zone:rotor`; `patch:inner` loads the DOF. S below is the sector's two periodic
pairs, `pair:theta_max+theta_min` and `pair:sliding_wrap_a+sliding_wrap_b`, each joining its two patches. In every case
the region nodes of state `mesh` are the regions `inspect_mesh` lists.

| Case | What | Expected beside the regions |
| --- | --- | --- |
| g01 | E1, a free rotor, annulus | K |
| g02 | E2, a constant torque `drive`, sector | K, S, `drive` loads the DOF |
| g03 | E4, table `drive`, limit `governor`, brake `brake`, sector | K, S, each of the three loads the DOF |
| g04 | E5, `rotor` and a lumped `motor`, sector | K, S; `motion:motor`, its DOF, which drives it; `shaft` and `shaft_damping` (no ground) load both DOFs; `speed_control` and `windage` load the motor's DOF and are driven by it |
| g05 | E6, the named pair `stage` of a file, with `drive` | K with `pair:mesh.interfaces.stage` in place of the generator's, which also joins `rotor_side` and `stator_side` (state `joined`); `drive` |
| g06 | P1, a prescribed motion, annulus | K without the load of `inner`, motion and DOF prescribed |
| g07 | F1, `zmin` a wall, `force_patches = ["inner"]`, `drive` | K, `drive` |
| g08 | g07 without `force_patches` | K, `drive`, `patch:zmin` loads the DOF |
| g09 | g01 with `inertia_from` a solid case `blade.toml` (F-1032's s00) in place of `inertia` | K, `solid_case:blade.toml` couples `motion:rotor` |
| g10 | R1, `region = "rotr"` | K with motion moves `cell_zone:rotr` (missing) in place of `cell_zone:rotor`; `drive` |
| g11 | R2, `a = "rotr.rotation"` | K; `drive` loads `dof:rotr.rotation` (missing) |
| g12 | `[mesh.sliding] motion = "rotr"` | K without the load of `inner`, `motion:rotr` (missing) drives the technique in place of `motion:rotor`; `drive` |
| g13 | R5, a prescribed `second` on the same region | K, `drive`; `motion:second`, its DOF, which drives it; it moves `cell_zone:rotor` |
| g14 | g05 with a file that does not exist | g05 without the load of `inner`; `cell_zone:rotor`, `rotor_side` and `stator_side` unknown, and no other region |
| g15 | the annulus with `angular_velocity = 1.0`, no motion | the technique, the pair and their three edges of K |
| g16 | the planar slider of `box_2d` | the technique and `pair:mesh.generator`, the technique joins the pair, both to `cell_zone:rotor` (state `run`) by moves and joins; `pair:xmax+xmin` joins its patches |
| g17 | the piston of ADR 0266 (`six_dof`, moving `xmin`) | `technique:dynamic_mesh` moves `xmin`, `xmin` loads it |
| g18 | the stage of ADR 0059 | `technique:sources.rotor` (mrf, zone `box`), no edge; `pair:mixing_plane` joins `plane_out` and `plane_in` |
| g19 | F-1032's b05, a frame on the zone `rotr` | `technique:sources.spin` moves `cell_zone:rotr` (missing) |
| g20 | `[cosim] patch = "xmin"` on a `box_3d` | `coupling_surface:cosim` couples `patch:xmin` |
| g21 | a box read from a file with `[mesh.periodic_pairs.along]` of `xmin` and `xmax` | `pair:mesh.periodic_pairs.along` joins both |
| g22 | the cavity of the test helpers; F-1032's c01 | nothing: regions only, no edge |
| g23 | F-1032's s00 (solid); `cyclic_ring.toml` (solid) | nothing; `pair:cyclic` joins `surface_set:ymin` and `surface_set:ymax` |
| g24 | F-1032's b01, which does not read | the empty graph |

## Checks

Kinds by rule 14. Every check calls the tool in process; the new test file is `crates/rcfd-mcp/tests/setup_graph_f1076.rs`.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| G1 the motion cases g01 to g14: the nodes (id, with kind or state) and the edges (from, role, to) against the table above, written out in the test | equal as sets, no duplicate, in every case | acceptance ("each expected node and edge is present and no other") | equal | exact | code verification |
| G2 the cases without a motion entry, g15 to g24: the same | equal as sets, no duplicate, in every case | acceptance ("a case without motions returns the graph of its regions and pairs"; the node and edge lists) | equal | exact | code verification |
| G3 every flow case that `inspect_mesh` takes: its regions (entity and name) against the region nodes of state `mesh` | equal as sets | acceptance ("nodes for the regions of the inventory (F-1023)") | equal | exact | code verification |
| G4 every edge of every case: `from` and `to` are nodes, `role` is one of the five, `path` is `mesh` or a path of the resolved settings; every node has a type of the table | every edge and node | acceptance (the five labels); ADR 0941, data model | all | exact | code verification |
| G5 the keys of F-1070 and F-1071 in settings given as JSON (`dynamic_mesh.region_motion`, `sources.spin.motion`, a motion `rotor`) | the motion drives each technique | ADR 0941, data model ("The techniques name a motion") | present | exact | code verification |
| U1 the reply without `setup_graph`, every page, at the default limit and at 500, of the base commit and of the head: F-1032's 17 cases, g01 to g21, the shipped example projects' cases | equal JSON, every page | acceptance ("the existing fields of the reply keep their values"); tolerances row 1 | equal | exact | unchanged default output |
| U2 `page` of a report with a large graph against `page` of the same report with an empty graph, without the field | equal at every offset | as U1 (the part of U1 that stays as a test) | equal | exact | unchanged default output |
| P1 pages of synthetic reports: 5 000 regions; a spec that fills the budget; diagnostics that fill half of it | each page's text at most 36 000 bytes; kept and omitted nodes and edges add up to the graph; no edge without its nodes; the nodes with an edge kept before those without | ADR 1007 D10 (the budget) | at most 36 000 | 1 | code verification |
| P2 every page of U1's head replies | text under 36 000 bytes | ADR 1007 D10 | under | 1 | code verification |
| W1 the project folder before and after every call | equal bytes, no file added or removed | acceptance ("nothing is written") | equal | exact | unchanged default output |
| T1 the tool-list tests, unedited: `tool_list_f275`, `project_list_f270`, `golden_every_tool_f1001`, `doc_counts_f1021`; the golden's file against the base | pass; the file unchanged | acceptance ("changes only by added entries or fields"); rule 3 | pass | exact | unchanged default output |
| X the existing files, unedited: `validate_case_corrected_f1032`, `validate_case_f1032`, `validate_case_feature_rules_f1116`, `rotor_rules_f1033`, `inspect_mesh_f1023` (rcfd-mcp), `analysis_setup_f1123`, `motions_connectors_f1069`, `rules_w19c`, `feature_registry_f1112`, `feature_registry_f1113` (rcfd-api), `--lib` of rcfd-api and rcfd-mcp, `docs_site` (rcfd-cli) | pass | rules 3 and 7 | pass | exact | unchanged default output |

U1 is made by a recorder, an ignored test of the new file that writes the replies to the folder named by an environment
variable, run once on the base's library code and once on the head's, and compared by a script in the scratch folder with
the temporary project path replaced. The replies are not committed: F-1079 and F-1080 add diagnostics to the same reply.

No shared solver file is touched, so `baseline_hashes` is not run. No Studio source is touched, and the inventory lists
tools and not the fields of a reply, so it does not change and `npm test` does not apply.

### Negative controls and mutations (rule 16)

Negative control NC: the comparison of G1 reports a graph with one edge removed, one node added and one state changed, each
as a difference. The mutations are made on the worktree with the file restored after each; MU1 is committed as
`crates/rcfd-mcp/tests/setup_graph_f1076.mutation.patch`.

- MU1 the end `b` of a connector gives no edge: G1 (g04) expected.
- MU2 the rotor walls are every fixed wall, not those of the rotor zone: G1 expected (`outer`).
- MU3 a motion that a technique names does not drive it: G1, G5 expected.
- MU4 the cyclic pairs of the mesh are not read: G1 (g02), G2 (g16) expected.
- MU5 a region the mesh does not have is given the state `mesh`: G1 (g10), G2 (g19) expected.
- MU6 the graph is added whole whatever the budget: P1 expected.
- MU7 the graph is added before the spec is paged: U2 expected.

## Decision rule

Done when every row above is met. Partial when any row misses or is not run: the miss is kept as an ignored
`*_known_miss` test with its limit and diagnosed. A failed negative control leaves its row unproven and the item partial.
Todo if the graph cannot be given without changing an existing field. The hosted gate is started once at the end and its
result is the lead's to read (the brief).

## What is not covered

The diagnostics over the graph (F-1077, F-1078). The pairs of an analysis set-up file (choice 4). Thermal contact
interfaces between solids, which are not surface pairs of the mesh. The body of a `six_dof` table as a motion with DOFs and
connectors (F-1070). Whether a linked solid case exists or reads: the graph names the file and the existing checks report
it. A named sliding sector pair (F-1092), whose mesh the plain mesh build refuses, gives regions of state `unknown`.

## Addendum 1: the first registered run missed G2; its diagnosis and the corrected run (2026-12-21)

Written after the first run of the new test file, at 734a13221, and before any change of the code and any second run.

The first run: 8 passed, 1 failed, 1 ignored (U1's recorder). **G2 was missed** in one of its 12 cases, `ring`
(`cyclic_ring.toml`, g23): 3 differences, the node `pair:cyclic` and its two `joins` edges absent. The other rows of that
run were met: G1 14 cases with 0 differences, G3, G4, G5, NC, P1, P2, W1, U2.

Diagnosis: a defect of the new library code, not of the test, the case or a limit. A solid case is read into more than one
settings tree. The table `[cyclic]` belongs to the second one (the tables of ADR 0866, `intermediate` in `solid_case.rs`),
and `setup_graph::solid` was given the first alone, which never holds it. The expected graph in the test is what the table of
cases above registered, and stays as it is.

Correction: `setup_graph::solid` reads `cyclic` from the case's file as parsed, which is how `solid_case.rs` itself
decides whether the table is given (`SolidCase::given`). Both names are the file's own strings.

The corrected run: the whole new test file, unedited, once, with every limit as registered. No `*_known_miss` test is
kept: the test and the limit are the same ones, and an ignored copy would pass. The decision rule applies to the corrected
run, and the first run's miss is reported beside it. U1, T1, X and the mutations had not been run at this point and are
run on the corrected code only.

## Addendum 2: the corrected run missed P2; its diagnosis and the second corrected run (2026-12-21)

Written after the corrected run of addendum 1 at 304d5d3df, and before any further change of the code.

At 304d5d3df the test file gave 9 passed, 0 failed (G2 with its case `ring` included), U1 gave 0 differences over 356 pages
of 53 cases, and T1 and X passed. **P2 was missed all the same.** Its limit is "under 36 000 bytes" on every page of U1's
head replies. A script over the recorded replies finds 3 of the 356 pages at exactly 36 000 bytes, all at `limit` 500:
`b09`, `g09` and `g13`. The largest page of the base is 35 965 bytes.

Neither test said so. `p2_every_page_is_under_the_budget` reads the pages at the default limit only (the largest 20 683
bytes), which is less than the row registers, and the recorder of U1 asserts at most 36 000 and not under.

Diagnosis: `setup_graph::attach` lets the graph fill the reply up to and including the budget. ADR 1007 D10 and row P1 allow
that; row P2 does not.

Correction: a graph fits when it is smaller than what the budget has left, so that a page with a graph has at most 35 999
bytes. The limit stays as registered. A test is added, `p2_every_page_at_the_largest_limit_is_under_the_budget`: the
pages of every seeded case at `limit` 500, each under 36 000 bytes. The existing tests of the file are not edited.
Mutation MU8, added: the graph may fill the budget to the last byte again; the added test is expected to fail.

The second corrected run: the whole test file, U1's head recording and comparison, the byte count over all 356 pages, T1
and X, each once, on the corrected code. The decision rule applies to that run; both misses are reported beside it.

## Addendum 3: results (2026-12-21)

All in the release profile, on the code of 8fc6dede2 (the second corrected run of addendum 2).

| Check | Limit | Measured | Met |
| --- | --- | --- | --- |
| G1 | equal as sets | 14 of 14 cases, 0 differences | yes |
| G2 | equal as sets | 12 of 12 cases, 0 differences (**first run: 3 differences in `ring`, addendum 1**) | yes, after a correction |
| G3 | equal as sets | 26 of 26 cases equal | yes |
| G4 | every edge and node | 362 nodes, 159 edges, 40 cases | yes |
| G5 | the motion drives each technique | 0 differences | yes |
| U1 | equal JSON, every page | 53 cases, 356 pages, 0 differ | yes |
| U2 | equal at every offset | equal | yes |
| P1 | at most 36 000 bytes | largest 35 990 (the first run; the correction of addendum 2 can only make a page smaller; the assertion passed again) | yes |
| P2 | under 36 000 bytes, every page of U1's head replies | largest 35 999 of 356 pages (**the corrected run at 304d5d3df: 3 pages of exactly 36 000, addendum 2**); at the default limit 20 683 | yes, after a correction |
| W1 | no file changed, added, removed | 0, 0, 0 | yes |
| T1 | pass; the golden unchanged | 4 files pass; no difference from the base under `crates/rcfd-mcp/tests/golden` | yes |
| X | pass | the 10 files, `--lib` of rcfd-api (161) and rcfd-mcp (18) and `docs_site` pass, 0 failed | yes |
| NC | each a difference | 1, 1, 2 differences | yes |

Mutations, each on the worktree, the file restored after it:

| Mutation | Expected | Caught by |
| --- | --- | --- |
| MU1 (committed as the patch) | G1 g04 | G1, g04, 2 differences |
| MU2 | G1 | G1, 10 cases (NC too) |
| MU3 | G1, G5 | G1 in all 14 cases, G5 (NC too) |
| MU4 | G1 g02, G2 g16 | G1 g02, g03, g04; G2 g16 |
| MU5 | G1 g10, G2 g19 | G1 g10, G2 b05 (g19), G3 (NC too) |
| MU6 | P1 | P1, P2 at limit 500 |
| MU7 | U2 | U2 |
| MU8 (addendum 2) | P2 at limit 500 | P2 at limit 500 only |

Deviations:

- Two corrections of the library code after a run (addenda 1 and 2), and one test added after the first run. No limit was
  changed and no test was edited. The defects were found by the registered rows, but P2's by a script over the recorded
  replies, since the test written first covered less than its row.
- A sliding technique that names a pair which does not exist gives a `pair` node of kind `missing`, by choice 3; the table of
  nodes above does not list that kind.
- U1's base recording was made on the base's library code with the new test file. U1 was recorded at the head twice,
  at 304d5d3df and at 8fc6dede2, with 0 differences in both.
- Of the 356 pages, 21, all at `limit` 500, hold so much spec that `setup_graph` is `null`. A smaller `limit` gives it, as
  "The page" registers; at the default limit no seeded case has a `null`.

Not run: `baseline_hashes` (no shared solver file touched) and `npm test` (no Studio source touched), as registered.
`rustfmt --check` on the tracked files of rcfd-api and rcfd-mcp and clippy of both with `-D warnings` are clean.

Found beside the item, and older than it: `validate_case` answers `ok: false` on valid sliding cases. The feature registry
(`crates/rcfd-api/rules/feature_registry.json`, feature `sliding`) lists `mesh.sliding.rotor_walls` as an attachment to a
patch, but the key is the enumeration `rotating` or `rest`, so the reply has the error VC200 "the mesh has no patch
'rotating'". All 15 seeded cases with `[mesh.sliding]` whose mesh is built have it in the replies of the base. It is left as it
is, because the acceptance keeps the existing fields; a follow-up is proposed below.

Size (actual): done; 0; 0; 1; 700000

(The bytes read are an estimate.)

Decision: **done** by the registered rule: every row is met on the second corrected run. Rows G2 and P2 were each missed
once before, by defects of the new code, and corrected under addenda written before the next run. If the lead holds that a
row missed on its first run keeps the item partial, the measured numbers of both are above.

## Open questions for the maintainer

1. May the description of the tool `validate_case` name the new field? A client that reads only the tool list does not
   learn of `setup_graph`. It changes one existing entry of `tools_list_project_f270.json`, which rule 3 does not approve in
   advance. (a) Yes: one sentence is added to the description and the lead re-records that entry. (b) No: the field stays
   described in `docs/mcp-tools.md` alone. Recommended: (a).

## For the lead: roadmap entries

Status of F-1076: done. Note:

> ADR 1261, 2026-12-21, done: validate_case returns the additive field setup_graph (regions, motions, DOFs, connectors, techniques, pairs, coupling surfaces and linked solid cases as nodes; moves, drives, loads, joins and couples as edges), equal to the expected graph on 26 of 26 seeded cases; the other fields are equal on 356 of 356 pages of 53 cases, every page stays under 36 000 bytes, nothing is written and the tools-list golden is unchanged; two rows (G2, P2) were missed once by defects of the new code and met after corrections registered in addenda 1 and 2.

Follow-up (the lead numbers it), key `sliding-rotor-walls-not-a-patch`, deps F-1116:

> validate_case raises no VC200 for mesh.sliding.rotor_walls, which is an enumeration and not a patch

> Every limit not stated here is registered in the ADR before the run. The feature registry no longer lists mesh.sliding.rotor_walls as an attachment to a patch; validate_case gives 0 diagnostics at that path on the 15 seeded sliding cases g01 to g13, g15 and g16 of ADR 1261, and ok true on those of them that have no other error; a check over the registry finds 0 attachments whose key is an enumeration in the schema; every other diagnostic of F-1032's and F-1116's seeded cases keeps its code, path and text.
