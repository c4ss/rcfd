# ADR 1329: F-1078 registration: diagnostics of interface pairs and of fluid-solid coupling pairs (CP002 to CP007, CP101, CP102)

Status: **REGISTERED 2026-12-22, written before any code of the checks and before any run.** Results go in addenda at the end; nothing above
them is changed after a run. Building waits for the lead's word on the questions below.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the lead's order of 2026-12-22 (there is no brief of its own; the last one of
this work is [this one](briefs/f1306-approved-edits.md), `docs/adr/briefs/f1306-approved-edits.md`) and under `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. Branch `f1078-interface-diagnostics` at 5daf52617, scratch folder
`E:/projects/cfd/w49i-work/f1078-interface-diagnostics-scratch`.

Size (agent): done; 1; 1; 3; 350000

## The item

F-1078: `validate_case` reports CP002 to CP007 (errors) and CP101 and CP102 (warnings) of the catalogue of
[ADR 0941](0941-solved-region-motion-connectors-and-setup-diagnostics-scoping-record.md). Clauses: a1 to a8, one per code in the order of the table below; b1 each code
fires on a seeded case at the expected path; b2 on none of the clean cases, also with meshes written out and imported; b3 an error blocks
`start_run`; b4 the F-240 rules keep their results. The goal adds: reports of clean cases keep their bytes.

## What was read

ADRs 0263, 0941, 1079, 1111, 1261, 1272, 1300, 1301 and, on `f1034-land`, 1312. Code: `validate_case.rs` and its modules, `mesh_interfaces.rs`, `sim/sliding.rs`, `motions.rs`,
`inertia_from.rs`, `analysis_setup.rs`, `cosim_case.rs`, `rotor_rules.rs`, `solid_case/motion_reference.rs`, `mode_wall.rs`, `cosim/mapping.rs`, `non_conformal.rs`. Nothing was
compiled or run.

- **F-1024 is partial and blocks no clause.** Its gap is the count of the elements a reader drops, for readers other than Gmsh's. CP006 reads `length_unit` of the
  sidecar, which `import_mesh` writes for every format.
- **The coupling pair exists only in a set-up file.** `coupling.pairs.<n>` (`flow_patch`, `solid_set`) of `cases/<name>.setup.toml` (F-1123) is the one place that
  names both surfaces. No key of a flow or solid case does: `cosim.patch` names the fluid side alone, and `motions.<n>.inertia_from` names an element set, not a wetted
  surface. To guess the pair from `inertia_from` would refuse running cases: the solid has a bore and a root that are not wet, and it is the whole rotor beside a sector of
  the flow. So the four codes on a surface pair are reported by `analysis_setup::check`, as VC261 and VC262 are (ADR 1301 D6). Question Q1.
- **The join already refuses a gap**, as VC110: above 1e-5 of the interface's size. CP002 to CP004 say what is wrong and where, beside VC110.

## The codes

"Raw mesh": the case's mesh before `mesh.interfaces` is applied, with the periodic pairs, as the sliding named pair reads it. All rules are coded checks.

| Code | Where reported, path | Rule | Threshold | Reason |
|---|---|---|---|---|
| CP002 error | `validate_case`, `mesh.interfaces.<n>` | the largest distance in radius of a node of one patch from the mean radius of the other, about the pair's axis, on the raw mesh; the worst point and its distance are given | above 0.01 of the local cell height (cell volume over face area, the least at that node) **and** above 1e-5 of the interface's size | radii, not distances to faces: a chord of a 10 degree face is 2 % of its length off the circle. The second bound is the join's own, so no accepted pair fires |
| CP003 error | `validate_case`, `mesh.interfaces.<n>.rotor_zone` | cells whose centre is on the other block's side of the interface, within its axial extent, in a face-connected group of which a cell shares a node with the other block or has its centre in one of the other's cells; the count and the worst cell | 1 cell | the side comes from the normals of the patch, so a rotor outside its stator is clean. Contact or overlap is asked for because a cup-shaped rotor has cells beyond its interface and runs |
| CP004 error | `validate_case`, `motions.<n>.region` | the motion that `mesh.sliding.motion` names, whose region shares a node with a cell outside it on the raw mesh; the count and the first point | 1 node | only the sliding technique moves a region against its neighbours. A rotating frame, MRF and `dynamic_mesh.region_motion` have conformal boundaries and run |
| CP005 error | set-up, `coupling.pairs.<n>.solid_set` | the share of the area of the solid set whose nodes lie off the flow patch by F-362's nearest-element map (`interface_rows`, `Unmapped::Nearest`); area and bounding box given | distance above 0.25 of the larger of the two local face sizes; share above 0.05 | 45 degree faces of two circles lie 0.10 of a face apart; 5 % leaves out edge strips |
| CP006 error | set-up, `coupling.pairs.<n>`; `validate_case`, `motions.<n>.inertia_from.solid_case` | (i) the sidecars state known units and `scale_f / u_f` differs from `scale_s / u_s` (a solid case has no scale: 1); (ii) set-up only: CP005's share is exceeded and all extents of the two surfaces are in one ratio near a power of ten other than 1; then CP005 is not reported | (i) 1e-6 relative; (ii) ratio within 10 % of the power, extents within 10 % of each other | (i) round-off; (ii) a small set on a long wall is ten times smaller and mapped, so the map must fail first |
| CP007 error | `validate_case`, `motions.<n>.axis` (link `inertia_from`); set-up, the same path in the flow case; the solid case's own path stays (ADR 1300) | the axis line the solid case states (`rotating`, a centrifugal load, `transient.speed_history`) is not the motion's | ADR 1300 D5: sine 1e-6; origin 1e-6 of the largest radius | one value for one fault. The opposite sense is no fault here: the inertia, the centrifugal load and the modes do not depend on it |
| CP101 warning | set-up, `boundaries.<patch>` of the flow case | a wall of the region of a motion that some pair's `flow_patch` lies on, in no pair | 1 patch | the rule of `setup_graph::rotor_walls` |
| CP102 warning | set-up, `coupling.pairs.<n>` | the share of the mapped area of the solid set for which no flow face within CP005's distance has a normal against the solid's (both outward) | dot product at least 0; share above 0.05 | "no face", not "the nearest": on a thin edge the nearest wall face may be the other side's |

**D1.** For a flow mesh that is a sector, the patch is repeated about its periodic axis before CP005, CP006 and CP102, so a whole rotor against a sector is clean.
**D2.** A flow mesh with an `empty` patch (2D) is left out of CP005, CP006 (ii) and CP102. A pair with VC261 or SU150 gets no CP code.
**D3.** The rows on pairs run in mode `coupled` only; the other modes use no pair.
**D4.** The CP rows come after those of ADR 1301; `check` is `coupling`. Nothing else in a report changes, so a case without a CP code keeps its bytes.
**D5.** The linked solid and both sidecars are opened only after `confine` (ADR 1303). Flow faces are searched by boxes, so the map is not quadratic in the faces.
**D6.** No case key, schema row, inventory row or data rule is added; `rules_w19c.rs` counts the data rules.
**D7.** Code: a new `validate_case/interface_checks.rs`, called at the end of `flow` and from `analysis_setup::check`.

## Seeds, controls and the clean set

| Code | Seeds (two each) | Control that must not fire |
|---|---|---|
| CP002 | stator ring 0.12 of a cell away; rotor off centre by 0.05 | gap of 0.005 of a cell (VC110 alone) |
| CP003 | a rotor ring reaching into the stator; stator cells named into the rotor zone | rotor outside the stator; cup-shaped rotor |
| CP004 | a named pair whose blocks share nodes at one end; the sliding region of a conformal file | the same region under MRF, a rotating frame, `region_motion` |
| CP005 | a quarter of the set without a wall; a pair with the wrong patch | 3 % without a wall; 24 against 17 segments; whole rotor against a sector |
| CP006 | sidecars mm and m without `mesh.scale` (both links); a solid 1000 times larger without sidecars | mm with `mesh.scale = 0.001`; `unknown`; a set 10 times smaller than its wall |
| CP007 | axis off by 1e-3; origin off by 1e-3 of the radius (both links) | 1e-8; the opposite sense; a solid case that states no axis |
| CP101 | two walls of the rotor, one in the pair; three walls, one in the pair | all in pairs; a stator wall left out |
| CP102 | the inner face of a shell paired with the wall outside it; half of a set turned | a blade 0.1 of a face thick, wet on both sides |

**Clean set C**, none may give a CP code: (C1) every tracked case and set-up file, the class F of ADR 1312 (242 files there), except the seeds of ADR 1300; (C2) sliding annulus, sector and planar
generator pairs, frozen annulus and sector, named annulus and sector, two frozen pairs of one mesh, a turned axis, a rotor outside, a cup-shaped rotor, `inertia_from` with one axis, the
controls above; (C3) the named annulus, the named sector and a coupling pair with their meshes written as native, CGNS and OpenFOAM files and brought in by `import_mesh`, so with sidecars; (C4) the
cases that the tests of `rcfd-api`, `rcfd-mcp`, `rcfd-runner` and `rcfd-workspace` build, by the hook of ADR 1312 (2042 there), in a scratch copy.

## Checks

`crates/rcfd-api/tests/interface_diagnostics_f1078.rs` (V1 to V6) and `crates/rcfd-mcp/tests/interface_diagnostics_start_f1078.rs` (V7), each run once.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| V1 | a1 to a8, b1 | the two seeds of each code: code, severity and path | 16 of 16, and no other CP code | acceptance | 16 | exact | code verification |
| V2 | a1, a4, a5 | the distance of CP002, the unmapped area of CP005 and the factor of CP006 on the seeds against the values they were made with | 1e-6 relative | tolerances, closed form | 1e-12 | 1e6 | code verification |
| V3 | b2 | the controls and C2 | 0 CP codes; those that run, 3 steps without a failure | acceptance | 0 | exact | code verification |
| V4 | b2 | C3 | 0 CP codes | acceptance | 0 | exact | code verification |
| V5 | b2 | C1; and C4 once in the scratch copy | 0 on a case that runs; every other one named with its cause | acceptance | 0 | exact | code verification |
| V6 | goal | the reports (diagnostics, spec, graph) of C1 and C2, base against head | equal bytes, less the folder's path | rule 3 | equal | exact | unchanged default output |
| V7 | b3 | `start_run` of a case that runs on the base and has CP007 alone: refused | code 1003 with CP007, nothing queued | acceptance | met | exact | code verification |
| V8 | b4 | unedited: `rules_w19c`, `rotor_rules_f1033`, `setup_warnings_w49j`, `validate_case_feature_rules_f1116`; `baseline_hashes` | 0 failed | acceptance | 0 | exact | unchanged default output |
| V9 | rule 7 | the list "Tests to run"; fmt, clippy, `docs_site`, the proposal check, every mutation patch applies | 0 failed | rule 7 | 0 | exact | code verification |

V7 needs the gate of F-1034, which is on `f1034-land` (46ffae5fd) and not in this base: question Q3.

## Mutations

Each once, in a copy; the first is committed.

| Id | Change | Caught by |
|---|---|---|
| MU1 | CP003 without the contact or overlap | V3 (cup) |
| MU2 | CP003 takes the rotor to be inside always | V3 (rotor outside) |
| MU3 | CP002 against faces, not radii | V3 |
| MU4 | CP004 for every technique | V3 (MRF) |
| MU5 | the sector is not repeated | V3 |
| MU6 | `mesh.scale` is not read | V3 |
| MU7 | CP006 (ii) without the failed map | V3 (long wall) |
| MU8 | CP102 looks at the nearest face alone | V3 (thin blade) |
| MU9 | CP007 is a warning | V1, V7 |

## Tests to run

Tests that hand over a diagnostics list (`validate_case`, `analysis_setup::check`):

- rcfd-api: analysis_setup_f1123, feature_registry_f1111, f1112, f1113, f1230, inertia_inside_project_f1261, participation_checks_f1118, periodic_partner_key_f1253, rotor_walls_f1250,
  sliding_deforming_case_f1044, sliding_turned_axis_f1209, solid_case_load_only_rigid_f1122, solid_case_rigid_region_f1121, solid_case_shell_sections_f1040, solid_reads_motion_history_f1074,
  solid_rigid_modes_f1080, validate_case_faulty_cells_f1248, the three validate_case_mesh_topology files, the three validate_case_shell files; on `f1034-land` also validate_case_sliding_join_f1270.
- rcfd-mcp: excluded_role_f1120, excluded_zone_f1119, load_only_role_f1122, region_roles_f1117, rigid_role_f1121, rotor_rules_f1033, setup_graph_f1076, the three validate_case files; on `f1034-land` also
  case_revisions_f1034.

Tests that refuse a pair, a gap or a motion through the build: mesh_interfaces_f1030, sliding_named_interface_f1031, sliding_sector_named_interface_f1092, motions_connectors_f1069, set_inertia_f1068.
Schema, inventory and tool lists: no row changes, and the 53 schema files and the tool-list files (`golden_every_tool_f1001`, `project_list_f270`, `tool_list_f275`, `doc_counts_f1021`, list_features) are run as they are.
`start_run`: start_run_golden_f1002, project_runs_w48f, project_w48f, structural_run_f990 and every other file that calls it.

## Existing tests that this breaks

`crates/rcfd-api/tests/analysis_setup_f1123.rs`, T2, T6 and T7: its clean set-up `k1` pairs `hub`, a cylinder of radius 0.05 m and height 0.05 m, with `wetted`, the skin of a blade within 0.021 m of the axis. The
nearest points are 0.029 m apart, so CP005 is right and the set-up is not clean. Proposed edit, one line and a new file: the copy of `solid_blade.msh` into the project's `meshes/` takes
`tests/analysis_setup_f1123/solid_hub.msh`, a ring that ends on that hub, with the same names `root`, `wetted` and `blade`. No assertion, seed or limit changes. Question Q2.

No other test is expected to break: `participation_checks_f1118` P2 has a pair that does not touch, but counts only the codes of ADR 1301.

## Decision rule

**Done** if every row holds in one run on one commit and every mutation is caught. **Partial** otherwise; also if the maintainer does not take a report in the set-up check (Q1) for "`validate_case` reports", with that as the gap.

## Not covered

A motion whose region no technique moves; interface pairs without a cylinder (the planar slider and the interface generators cannot be made with a gap; a mixing plane's two planes may stand apart); a partner given
only over the cosimulation protocol; the order of the points of a pair; pairs of 2D meshes.

## Open questions for the maintainer

- **Q1.** CP005, CP101, CP102 and the pair form of CP006 and CP007 are reported by the check of the set-up file, not by the tool `validate_case`, and nothing starts a set-up, so b3 has no meaning for them. Accept this, as for VC261 and
  VC262 (recommended), or add a key that names the wetted set to `inertia_from`?
- **Q2.** The edit of `analysis_setup_f1123.rs` above (recommended).
- **Q3** (the lead). Merge `f1034-land` into this branch before the code, for V7 and for the corrected mesh of a sliding sector (recommended).
- **Q4.** The description of the tool `validate_case` names CP007 alone. May it name CP002, CP003, CP004 and CP006 too (`crates/rcfd-mcp/src/project.rs`, `tests/golden/tools_list_project_f270.json`, `docs/mcp-tools.md`)?
  Not edited until answered.

## Amendment 1 (2026-12-22, before any build or run)

Points found while the code was written. No threshold is relaxed for a seed.

- **A1.** Q3 is answered yes by the lead: `f1034-land` (46ffae5fd) is merged (4032e551b). Q1, Q2 and Q4 are with the maintainer. The set-up codes are written as designed; without a yes to Q1 the item ends partial.
- **A2, CP002.** The second bound is 2e-5 of the interface's size, not 1e-5: the join takes both patches within 1e-5 of one radius, so two accepted patches may differ by twice that. The size is that of the full circle,
  `hypot(2 pi r, axial extent)`, so on a sector the bound is the larger one.
- **A3, CP003.** A cell counts as beyond the interface when its centre is beyond the largest node radius of the other block's patch (within the smallest radius of its face centres, on the other side), not beyond the
  mean radius: a coarse ring has facets off the circle.
- **A4, CP005 and CP102.** A solid face is classed by the mean of its nodes, with its whole area, not node by node: a face that ends at the edge of the wall is then not half counted. Faces of more than 4 nodes on the
  flow side are split in a fan.
- **A5.** `analysis_setup` reads the region names on `sim::checked_mesh`, the mesh the run starts on, as `validate_case` does since F-1270. A set-up of a sliding named sector was refused with SU120 before, a false error; no other set-up changes.
- **A6, CP004 seed 2** is a named pair with common nodes all along the interface. `[mesh.sliding]` on a file is refused without the name of a pair, so the sliding region of a conformal file is not a case of its own.
- **A7, CP007.** A solid case whose `speed_history` takes the axis from a motion's file and states no origin gives its direction only; the origin is not compared.
- **A8, V1.** The 16 seeds give 19 rows, for CP006 (sidecars) and CP007 are seeded on both links. **V2** adds the area of the set and the share of CP102.
- **A9, V4.** The three formats are written by the test, and so is the sidecar (`length_unit`, the one key read); `import_mesh` is not in reach of `rcfd-api`'s tests.
- **A10, V5.** Class C1 is every `.toml` file under `cases/` and `crates/` with a `[mesh` table, and every `.setup.toml`, read where it lies. A file whose mesh is not beside it is checked without a mesh.
- **A11, C2.** The planar generator pair and two frozen pairs of one mesh are left to C4, whose cases hold both. The cup-shaped rotor is a third ring of the rotor zone that touches nothing; it and the gap of 0.005 of a
  cell are checked and not run.
- **A12, D7.** `interface_checks::flow` also runs when the mesh does not build, since the join refuses most of these faults as VC110. It takes the diagnostics and returns them with its own at the end, so that the committed
  mutation patch of F-1118 still applies.

## Amendment 2 (2026-12-22, before the registered run)

The test file was run once on the base (4032e551b), which has none of the codes, to see that the controls are clean cases there. Some of its set-ups were not:

- **B1.** 24 against 20 segments: the join refuses the pair (72.3 degrees non-orthogonal, limit 70). The rings have 48 and 40 segments now; the radial cells, and so the gaps, are the same.
- **B2.** A steady case of a fluid at rest converges in one step. Every case starts from a velocity of 0.1 m/s.
- **B3.** `dynamic_mesh.region_motion` refuses a motion with a `region`, so this control of CP004 has the motion without one; its patches move with the mesh and are all walls.
- **B4, V4.** The CGNS reader and writer keep no cell zones and a mesh recipe (F-1027) does not read CGNS, so no interface pair can come from a CGNS file: the CGNS form has the coupling pair alone, 7 rows in place of 9.
- **B5, V5.** Class C1 also takes `bench`, `docs` and the two `example-projects` folders and every `case.json`; only `bench/large` (three generated single-block cases of up to 1e6 cells) is left out.
- **B6, V6.** The digests of the base are recorded in the test: the 18 cases of C2 and the 252 files of C1. All other rows of V3 to V5 hold on the base.

## Amendment 3 (2026-12-22, before the C4 sweep)

- **E1, a void run.** The first start of V1 to V6 at 767ee36d5 is not a run of this record: the base copy and this folder shared a target folder, their crates have one hash there, and cargo linked the base's library (0 of
  19 seeds, no CP code in the library file). After `cargo clean -p rcfd-api` the run was made on the code of 767ee36d5. No code, seed or limit changed in between.
- **E2, class C4.** The checks return at once for a case without an entry of `mesh.interfaces`, without `mesh.sliding.motion` and without a solved motion with `inertia_from`. The sweep therefore runs the test programs of the four
  crates whose files name `mesh.interfaces`, `mesh.sliding` or `inertia_from`, and the lib tests of `rcfd-api`, not all 549. The hook in `Simulation::new` validates every case that builds there and writes its CP codes.

## Amendment 4 (2026-12-22, after the first runs, before the run of its two rows)

- **F1, MU2 was not caught.** V3's rotor outside its stator stays clean when the rotor is always taken to be inside: all its cells then count as beyond the interface, but they touch nothing, and the contact rule drops them. The
  control cannot see the fault. Row **A6** is added: the third ring of cells reaching into the stator, with the rotor inside and outside; the count of CP003 is exactly the 192 cells of that ring. MU2 must fail it.
- **F2.** Row **A5** is added for amendment 1's A5: a set-up of a sliding named sector that runs 3 steps has no diagnostic.

## Addendum 1: results (2026-12-22)

Written by Claude Opus 5.6 (`claude-opus-5-6`). Nothing above is changed but by the amendments. Release profile, Windows, a shared machine under load.

| Check | Limit | Measured | Met |
|---|---|---|---|
| V1 | 16 of 16 seeds, no other CP code | 16 of 16 (19 of 19 rows), each at its path with its severity, line and suggestion | yes |
| V2 | 1e-6 relative | at most 3.8e-14 over 8 numbers | yes |
| V3 | 0 CP codes; 3 steps without a failure | 0 in 29 cases; the 16 that are run take their 3 steps | yes |
| V4 | 0 CP codes | 0 in 7 (native 3, OpenFOAM 3, CGNS the coupling pair alone, amendment 2) | yes |
| V5, class C1 | 0 | 0 in 252 files | yes |
| V5, class C4 | 0 on a case that runs, but the seeds | 448 distinct cases built, 156 of them with a named pair, a sliding motion or `inertia_from`; CP codes on 4, all of them the seeds of V1 and V7 | yes |
| V6 | equal bytes | 18 cases and 252 files: the digests of the base | yes |
| V7 | 1003, CP007, nothing queued | as registered; the same case with one axis starts; the refused case finishes its 4 steps with `rcfd run`, which has no gate | yes |
| V8 | 0 failed | 0 failed, all unedited; `baseline_hashes` unedited | yes |
| V9 | 0 failed | 1221 passed, **3 failed: T2, T6 and T7 of `analysis_setup_f1123`**, as registered (Q2); clippy, rustfmt and `docs_site` clean; every mutation patch applies | **no** |
| A5 | no diagnostic, 3 steps | none; 3 steps; the base answers SU120 | yes |
| A6 | 192 cells, twice | 192 and 192 | yes |

**The three failures.** The set-up of `analysis_setup_f1123` pairs a hub with a blade skin 0.029 m away, so CP005 is right. The file is not edited. In a scratch copy with the edit of Q2 (`solid_hub.msh` in place of `solid_blade.msh`,
one statement) all 8 tests of the file pass; without it 5 pass and 3 fail.

**Changed output: SU120 on sliding named sectors.** `analysis_setup::check` now builds the flow mesh as `validate_case` does (amendment 1, A5). It touches every set-up, in any mode, whose flow case slides (`[mesh.sliding]`) a
named pair (`interface`) of a mesh file with rotational `mesh.periodic_pairs`. Before, each was refused with SU120, "the interface join does not carry periodic pairs", though the case runs; now its region names and pairs are checked. None of the
18 tracked set-up files is of this kind; the one example is A5's. No other set-up gets another mesh.

**Mutations.** MU1 and MU3 to MU9 are caught as registered, MU4 by the rotating frame alone (the MRF case names no motion). **MU2 was not caught by V3**: the control could not see it (amendment 4). It is caught by A6.
MU1 is committed as a patch.

**A void run and set-ups corrected.** One start had the base's library linked (amendment 3). Set-ups that were not clean on the base were corrected before the run on the code (amendment 2). No threshold of a code changed after amendment 1.

**The sweep** covers the test programs that name the keys the checks read, not all 549 (amendment 3).

**Not proven.** An interface pair from a CGNS file cannot be made; the sidecars of V4 are written by the test, not by `import_mesh`; meshes above 1e5 cells were not timed.

Size (actual): partial; 0; 0; 3; 450000

Decision: **partial**. The codes work as registered, but CP005, CP101 and CP102 and the coupling-pair forms of CP006 and CP007 are given by the check of the set-up file and not by `validate_case`, which only the maintainer can accept (Q1), and
three existing tests fail until Q2 is answered. With a yes to both the item is done.

### For the lead: roadmap entries

> status: partial

> ADR 1329, 2026-12-22, partial: validate_case reports CP002 (gap of an interface pair above 0.01 of the local cell), CP003 (cells on the wrong side), CP004 (a sliding region that shares nodes with cells that do not slide), and, through inertia_from, CP006 (length units of the import records that mesh.scale does not reconcile) and CP007 (two axes); the check of a set-up file reports, for its coupling pairs, CP005 (a wet surface without a wall), CP006, CP007, CP101 (a wall in no pair) and CP102 (surfaces that do not face each other). 16 of 16 seeds fire at their path; no code on 29 controls, 7 pairs read back from native, OpenFOAM and CGNS files, 252 case files of the repository and 448 test-written cases but the seeds; reports of clean cases keep their bytes; start_run refuses a case with CP007 alone and queues nothing. The set-up check no longer refuses a sliding named sector with SU120.

> gap: CP005, CP101, CP102 and the pair forms of CP006 and CP007 are given by the check of the set-up file, not by validate_case: no case key names both surfaces (question Q1). T2, T6 and T7 of analysis_setup_f1123 fail until its fixture is replaced (question Q2; proven in a scratch copy).

The same entries are in `docs/roadmap/proposals/1329-F-1078.json`.
