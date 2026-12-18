# ADR 1165: F-305 registration: local remeshing in the case tree (compressible solver)

Status: **REGISTERED 2026-12-16, written before any code of F-305 and before any run of its checks.** What was done
before this text: reading (below), the arithmetic of "Estimates", and one download of the logs of the gate run
49646095945 to read its failed tests. No code or test of this work exists yet, and nothing was built or run. Results go
in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f305-remeshing-in-case-tree.md` ([the brief](briefs/f305-remeshing-in-case-tree.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f305-remeshing-in-case-tree`,
at the brief's commit 4e585de40 (`4e585de40eaba3e31b20f25f1bf06b3cb3b26c82`), the base B of this work. Scratch folder
`E:/projects/cfd/w49i-work/f305-remeshing-in-case-tree-scratch`.

Size (agent): done; 0; 1; 1; 420000

## The item

The acceptance of F-305 (read from `docs/roadmap.json` by a script), unchanged: "dynamic_mesh.deformation = remeshing
runs a compressible case from the CLI; the tetrahedral generator and h0 in an optional table so existing case hashes are
unchanged." The note: "From ADR 0215 question 1, recommendation taken." Its deps are F-247 (done) and F-259 (partial).
This work is the whole item. Clauses:

- **c1** `dynamic_mesh.deformation = "remeshing"` runs a compressible case from the CLI;
- **c2** the tetrahedral generator and `h0` are in an optional table;
- **c3** existing case hashes are unchanged.

[ADR 0215](0215-f247-registration-local-remeshing-on-unstructured-tetrahedral-meshes.md) question 1, option (a), the
recommendation this item takes, names the checks: "a follow-up registration under F-259's checks (located errors, a tree
run equal to the library run to 1e-12, a case without the new behaviour bit-identical)". They are registered below with
c1 to c3.

## What was read

- `AGENTS.md`, the rules (version 6) and the brief, in full, before anything else.
- The entries of F-305, F-247 and F-259 in `docs/roadmap.json` (by a script).
- [ADR 0215](0215-f247-registration-local-remeshing-on-unstructured-tetrahedral-meshes.md) in full (F-247: M0, M1 to
  M7, S1, amendments 1 to 3, addendum 1, Q1 to Q7).
- [ADR 0191](0191-f259-registration-case-tree-and-cli-wiring-of-layering-and-compressible-ale.md) and
  [ADR 0257](0257-f259-registration-tree-wiring-of-prism-and-incompressible-layering-and-moving-characteristic-faces.md)
  (their heads, how the tree runs a layered piston, the optional tables).
- `crates/rcfd-api/src/dynmesh.rs` in full; `crates/rcfd-api/src/comp.rs` (`advance_moving`); `crates/rcfd-api/src/sim.rs`
  (`build_mesh`, the `box_3d` branch of the generators); `crates/rcfd-mesh/src/remesh.rs` (the public API:
  `TetRemesher::from_tet_mesh`, `move_plane_with_band`, `mesh`, `remesh`, `min_quality`, `remap`, `box_planes`,
  `RemeshSettings::for_size`); `tetmesh::TetOptions`, `tetrahedralize`, `surface::box_surface` (signatures).
- The tests `crates/rcfd-fv/tests/remesh_f247.rs` (head: M0, its hash), `crates/rcfd-api/tests/layering_ale_f259.rs`
  (the tree-against-library pattern), `crates/rcfd-cli/tests/layering_ale_f259.rs` (X1, X2),
  `crates/rcfd-api/tests/case_hashes_w48u.rs` (H1), `crates/rcfd-api/tests/baseline_hashes.rs` (head),
  `crates/rcfd-api/tests/case_schema_page.rs` (head: P1 asks every table of the schema to be named on
  `docs/case-schema.md`), `crates/rcfd-api/src/case.rs` (`locate_line`).
- `.github/workflows/gate.yml` (the jobs and steps), `apps/studio-web/capabilities/inventory.json` (the rows of
  `dynamic_mesh`), `docs/case-schema.md` (the section of `dynamic_mesh`).

No outside source is needed: nothing here is a new algorithm. The mesh is ADR 0215's M0 recipe
(`tetrahedralize(box_surface(...), size h0, quality_sweeps 3)`), the motion is its band of amendment 2 (`w = 2 h0`), the
event and the conservative remap are its M3 to M7, and the compressible ALE step is ADR 0090's. This item calls them from
the case tree as ADR 0191 called the layer stack.

## Design

**D1. The optional table `[dynamic_mesh.remeshing]`** (absent from every case that does not write it, as
`[dynamic_mesh.compressible]` of ADR 0257):

- `generator`, enumeration with the one value `"tetrahedral"` (default): the mesh is
  `tetmesh::tetrahedralize(surface::box_surface([0, 0, 0], [lx, ly, lz], [nx, ny, nz]))` with `size = h0` and
  `quality_sweeps = 3` (ADR 0215 M0's recipe), handed to `TetRemesher::from_tet_mesh` with `box_planes` and
  `RemeshSettings::for_size(h0)`; the case's mesh is `TetRemesher::mesh()` (patches `xmin, xmax, ymin, ymax, zmin, zmax`,
  all walls, the names of `box_3d`).
- `h0`, float, default 0: the target edge length in m, required `> 0` (ADR 0215 S1: `l_min = 0.5 h0`, `l_max = 2 h0`).

`dynamic_mesh.deformation` gains the value `"remeshing"`. The enumeration's default stays `"rigid"`.

**D2. Where the mesh is built.** `build_mesh`'s `box_3d` branch: when the table is written, the mesh of D1; otherwise
exactly as now. One new function in `dynmesh.rs` builds the remesher from the case; `sim.rs` gains one match arm line.

**D3. The run.** `DynMesh` holds the remesher (`Option`), built in `from_case` from the case again and compared with the
case's mesh bit for bit (as `Layers::same_mesh`). `compressible_geometry(t_new)`: `move_plane_with_band(xmax, lx +
d_x(t_new), 2 h0)`, then the geometry of `mesh()`. `layer_event` (called by `comp.rs` after every step, unchanged) gains
the remeshing branch: `remesh()`; on a change, the geometry of the new mesh and `remesh::remap` of the state with the
solver's cell volumes before and the new ones after. `comp.rs` is not edited (it already replaces the mesh and rebuilds
its shadow fields after an event).

**D4. Static checks (located errors)** in `dynmesh::check`, refused with the path named:

| Id | Input (from the case P-R below) | Path |
| --- | --- | --- |
| E1 | `deformation = "remeshing"` without the table | `dynamic_mesh.remeshing` |
| E2 | the table with `deformation = "smoothing"` | `dynamic_mesh.remeshing` |
| E3 | the table with `dynamic_mesh.enabled = false` | `dynamic_mesh.remeshing` |
| E4 | `h0 = 0.0`, and `h0 = -0.01` | `dynamic_mesh.remeshing.h0` |
| E5 | `solver.algorithm = "pimple"` with remeshing | `dynamic_mesh.deformation` |
| E6 | `mesh.generator = "box_2d"` | `mesh.generator` |
| E7 | `moving_patches = ["xmin"]` | `dynamic_mesh.moving_patches` |
| E8 | `displacement_expression_y = "0.01 [m]"` | `dynamic_mesh.displacement_expression_y` |
| E9 | `[mesh.box_3d] section = "rectangles"` | `mesh.box_3d.section` |
| E10 | `[mesh.transform] rotate_z_deg = 5.0` | `mesh.transform.rotate_z_deg` |
| E11 | `fixed_patches = ["xmin"]` | `dynamic_mesh.fixed_patches` |

A failure of the mesher or of an event during the run is the run's `dynamic_mesh: step N, t = ...:` message (as a
layer failure).

**D5. Not built.** Remeshing on the PISO/PIMPLE path (ADR 0215 Q3), other generators or a mesh file, other quality
sweeps (fixed 3), a different band width (fixed `2 h0`), the Studio's lists and preview of the tetrahedral `box_3d`.

## Set-ups

P-R: `box_3d` with `nx = 20, ny = 2, nz = 2, lx = 1.0, ly = lz = 0.1`; `[dynamic_mesh.remeshing] h0 = 0.035` (so the mesh
is ADR 0215's M0); `solver.algorithm = "compressible"`, the solver keys of ADR 0191's P-T (HLLC, van Leer, RK3, CFL 0.4,
gamma 1.4, rest state `rho = 1, p = 1`); `deformation = "remeshing"`, `moving_patches = ["xmax"]`,
`displacement_expression_x = "-0.3 [m] * (1 - cos(pi * t / 4 [s]))"`; `end_time = 4.0` (the piston at `x = 0.4`, full
compression). The library run L-R: a loop written in the test with library calls only on the tree's schedule (`dt =
max_dt()` clipped to the end time, the piston at `1 + d_x(t + dt)` by the same compiled expression, `move_plane_with_band`
with `w = 0.07`, `step_ale`, `remesh()`, `remap`, `replace_mesh`), as ADR 0191's library runs.

P-X (the CLI): P-R with `end_time = 2.0` and three reports (`volume_integral` of `rho`, `volume_average` of `p`,
`maximum` of `p`), written to a temporary folder.

## Estimates (arithmetic done beforehand)

- Steps: ADR 0215's development set-up D-b (a tetrahedral piston of 1742 cells, `h0 = 0.035`, `T = 4`) took 14613 steps
  to `2T`; to `T` about half, **about 7000 steps** for P-R and 3000 for P-X. ADR 0215's P-T took 193 s for 55497 steps,
  3.5 ms a step, so P-R about 25 s per run on this machine.
- Per step the piston moves at most `0.3 pi / 4 x dt = 0.236 x 9e-4 = 2.1e-4`, far below the band `0.07` that
  `move_plane_with_band` requires.
- `p V^gamma` at `T`: D-b gave 9.4e-5 at `T` (ADR 0215 amendment 2); estimate 1e-4. Events: D-b had 1433 to `2T`;
  estimate 700 for P-R. Smallest mean ratio: D-b 0.288; estimate 0.28. Mass per step: ADR 0215 B2s 7.6e-15; volume
  against `0.01 x_p`: B3 5.0e-15.
- The tree run and the library run do the same floating-point operations in the same order: estimate 0 difference.
- N1: without events ADR 0215 N2's piston (`T = 16`) reached a mean ratio of 0.2 at `x_p = 0.857`; with `T = 4` that
  position is reached at `t = 4/pi x acos(1 - 0.143/0.3) = 1.33`.

## Checks and limits (fixed here, before any code)

All in release. New test files: `crates/rcfd-api/tests/remeshing_tree_f305.rs` (K, R, N1, E, D1) and
`crates/rcfd-cli/tests/remeshing_tree_f305.rs` (X1, X2). None is ignored.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| X1 (c1) | `rcfd run` of P-X exits 0; the last value of each report in `monitors.csv` against an in-process run of the same text; `solution.vtu`'s cell count equals the in-process one; the in-process final mesh's owner and neighbour lists differ from the initial mesh's (the topology changed by events) | relative `<= 1e-12`; as stated | F-259's acceptance ("a tree run equals the library run to 1e-12"; ADR 0191 X1) | 0 | inf | code verification |
| X2 (c1) | `rcfd validate` of P-X with `h0 = 0.0` exits 3 and names `dynamic_mesh.remeshing.h0` with the line number of `h0` | as stated | F-259's acceptance (located errors) | holds | - | code verification |
| K (c2) | `build_mesh` of P-R equals `TetRemesher::from_tet_mesh(tetrahedralize(box_surface([0;3], [1, 0.1, 0.1], [20, 2, 2]), size 0.035, quality_sweeps 3), ...).mesh()`: content hash and point bits; the tetrahedral mesh's FNV hash is ADR 0215's M0 record `aaf8f4c36f6446e4` with 1711 cells; patches `xmin, xmax, ymin, ymax, zmin, zmax`; with `h0 = 0.05` the cell count differs from 1711 | as stated | ADR 0215 P0 (the M0 record) | holds | - | code verification |
| D1 (c2, c3) | P-R without the table and with `deformation = "rigid"`: `to_json` and `to_toml` have no key `remeshing` under `dynamic_mesh`, and `build_mesh` gives `gen::box_mesh([20, 2, 2], [1, 0.1, 0.1], uniform)` bit for bit (80 hexahedra); with the table the settings hash differs from the one without (the table is read) | as stated | F-305's acceptance ("optional table") | holds | - | unchanged default output |
| H1 (c3) | `case_hashes_w48u` (H1 against R0), unedited | pass | F-305's acceptance ("existing case hashes are unchanged") | pass | - | unchanged default output |
| BH (c3) | `baseline_hashes`, unedited | pass | rule 3; the brief | pass | - | unchanged default output |
| R-eq | P-R through the tree against L-R: the same number of steps, the same cell count after every step, `rho`, `p` relative to their largest library value and `u` relative to `c0 = sqrt(1.4)`, and the final time | `<= 1e-12` | F-259's acceptance; ADR 0215 Q1 (a) | 0 | inf | code verification |
| R-A1 | tree P-R: `p_bar V^gamma / (p0 V0^gamma) - 1` at `t = 4` | `abs <= 2e-2` | F-247's acceptance (ADR 0090 A1) | 1e-4 | 200 | solution verification |
| R-B4 | L-R: events that changed the mesh | `>= 5` | F-247's acceptance | 700 | 140 | code verification |
| R-Q | L-R: the smallest mean ratio after every step and every event | `>= 0.2` | F-247's acceptance ("the ADR threshold"; ADR 0215 M2, `Q_min`) | 0.28 | 1.4 | code verification |
| R-B2s | tree P-R: every step, `sum rho V` against the step before | relative `<= 1e-13` | F-247's acceptance (conservation to 1e-13 relative; ADR 0215 B2s) | 7.6e-15 | 13 | code verification |
| R-B3 | tree P-R: after every step, `sum V` against `0.01 x_p(t)` | relative `<= 1e-13` | F-247's acceptance; ADR 0215 B3 | 5e-15 | 20 | code verification |
| E | each input of D4 through `parse`, `semantic_errors`, then `Simulation::new`: the diagnostics name the path of D4 | as stated | F-259's acceptance (located errors) | holds | - | code verification |
| N1 (control) | L-R without `remesh()`: the time at which the smallest mean ratio first falls below 0.2, or a step or `mesh()` fails | `< 4` | shows that R-Q and the run need the events (ADR 0215 N2) | 1.33 | 3 | negative control |
| G | the registered run (below) | the rule below | the brief | - | - | unchanged default output |

**D-files (a precondition).** `git diff B -- crates` shows only `crates/rcfd-api/src/dynmesh.rs`,
`crates/rcfd-api/src/sim.rs` (the `box_3d` arm), the two new test files and the mutation patch; no golden, hash table,
fixture or existing test changes; `docs/roadmap.json` and the ledger unchanged.

**The Studio inventory** (`apps/studio-web/capabilities/inventory.json`, regenerated by `npm run capabilities`) is not
edited. It would change: the row `case:dynamic_mesh.deformation` gains `"remeshing"` in its `enum` (a changed row, not
only added ones), and it would gain the rows `case:dynamic_mesh.remeshing.generator` (string, enum `["tetrahedral"]`) and
`case:dynamic_mesh.remeshing.h0` (number), with `case_key` raised by 2. That edit waits for the maintainer's word at the
merge (question Q1). The gate does not run the Studio's npm tests.

## Mutations (rule 16)

Each is applied alone on a scratch copy of the final tree by an exact text replacement, the named test is run once, and
the file is restored and compared byte for byte.

| Id | Mutation | Must fail |
| --- | --- | --- |
| MU1 (committed as `crates/rcfd-api/tests/remeshing_tree_f305.mutation.patch`) | the remeshing mesh with `quality_sweeps = 0` instead of 3 | K |
| MU2 | the event's remap with the new mesh's volumes as the old ones | R-eq or R-B2s |
| MU3 | the band `w = h0` instead of `2 h0` | R-eq |
| MU4 | `layer_event` ignores the remesher (no event in the tree) | R-eq (or the run fails) |
| MU5 | the check of `h0 > 0` removed | E |
| MU6 | the table not optional (`.optional()` removed) | D1 |

## The registered run

One full gate on GitHub on the final head: `git push origin HEAD:refs/heads/gate/f305-remeshing-in-case-tree`, then
`gh workflow run gate.yml --ref gate/f305-remeshing-in-case-tree -f os=windows-latest -f shards=4`, read when it has
finished (jobs, `gate-*` artifacts, logs), then `git push origin --delete gate/f305-remeshing-in-case-tree`.

**The base.** The brief names two. Its decision section says the latest completed Windows gate at or before the brief's
commit, "49811001639 had none"; its task names 49646095945 at c7260ba40 (main's scheduled gate, red). 49811001639 is the
gate of 0c0f3f895 (`gate/gate-red-four-test-fixes`), which is an ancestor of B, so B holds its fixes; it finished with
every shard green: **its failed set is empty, and it is the base of this rule.** The failed set of 49646095945 (from its
`gate-*` logs, read before this text: among them `b_m_the_record_of_main`, `view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn`
and `z3c_solid_files_accepted_and_no_violation`) is listed beside it in the addendum for information only.

**Rule G.** The run is met when every test this work added (the 7 test functions of the two new files: K, D1, E, R (R-eq, R-A1, R-B4, R-Q, R-B2s, R-B3 in one test), N1, X1, X2) is in its test
log as `ok`, the fmt and clippy steps pass, and its set of failed tests holds no test that failed nowhere in the base
run 49811001639. A failed test outside the base's is this work's miss until shown otherwise, with the evidence.

**Local runs** (this machine is not the gate; release, `CARGO_BUILD_JOBS=2`, `CARGO_TARGET_DIR` in the scratch folder,
one at a time, the free commit memory read before each build): `cargo check`; the two new test files; H1 and
`baseline_hashes`; `case_schema_page` (the page is edited); `docs_site` (`docs/` is touched); each mutation against its
test; `cargo fmt -p rcfd-api -p rcfd-cli --check`; `cargo clippy -p rcfd-api -p rcfd-cli --all-targets -- -D warnings`;
`python scripts/roadmap_proposals.py check --start 1209`; `python scripts/process_report.py --check`.

## Decision rule

Done for F-305 if every check of the table holds in the registered run (and in the local runs before it) with no
amendment, D-files holds, the defaults are bit-identical (D1, H1, BH) and each mutation is caught; partial otherwise, with
the miss named. A miss of a limit becomes an ignored `*_known_miss` record with the limit intact (rule 2). The inventory
edit (Q1) is outside the acceptance and does not change the decision.

## Open questions for the maintainer

- **Q1. The Studio inventory.** The schema change alters one row (`dynamic_mesh.deformation` gains `remeshing`) and adds
  two. Options: (a) the lead regenerates the inventory at the merge with `npm run capabilities` as the rows above; (b)
  leave the inventory behind the schema until a Studio item. Recommendation (a): the change is the schema's own, and the
  altered row only gains an enumeration value. It is not taken here, since the changed row is outside the class of
  additive golden edits approved in advance (rule 3).

## Amendment 1 (2026-12-16, after the registered run of the rcfd-api file and before any corrected run)

The registered run of `cargo test -p rcfd-api --release --test remeshing_tree_f305 -- --nocapture --test-threads=1` on
the code of 6df200e98 (run once, 81.9 s) gave: K, E and N1 met; **R-Q missed**; **D1 a defective set-up**. No limit
changes.

- **R-Q, a miss.** The smallest mean ratio of L-R after every step and every event is **0.1404** against the limit 0.2.
  Every other check of the test was measured in the same run and met (R-eq 0 in `rho`, `p`, `u` and time over 7799
  steps with the same cell count after every step; R-A1 2.352e-4; R-B4 258 events; R-B2s 5.20e-15; R-B3 4.66e-15). R-B2s
  and R-B3 were printed, not asserted, since the test stopped at R-Q. Reading (to be diagnosed, not tuned): ADR 0215's Q
  (0.2407) was measured with the stroke `T = 16`; P-R takes `T = 4`, so the piston moves about four times as far per
  step, and the cells next to it fall further below `q_trigger` before the event after the step repairs them. The
  remesher, its thresholds and the tree are unchanged by this; the tree equals the library run bit for bit.
  By rule 2 the test becomes the ignored record `r_remeshed_piston_through_the_tree_equals_the_library_run_known_miss`,
  its body and limits unchanged. A new test `r2_remeshed_piston_through_the_tree_equals_the_library_run` runs the same
  P-R and L-R and asserts R-eq, R-A1, R-B4, R-B2s and R-B3 with the registered limits, so that the gate keeps the
  wiring checks; R-Q is not asserted there (its miss stands). R2 also prints, with no limit, for the diagnosis: the
  smallest mean ratio after the steps alone (before an event) and after the events alone, and the time of each.
- **D1, a defective set-up.** Its last assertion parsed P-R with the table removed and `deformation = "remeshing"` left,
  which is E1's refused input, so `parse` panicked before any D1 assertion. Corrected test
  `d1b_without_the_table_the_case_is_unchanged`: the same body, with "the table is read" shown as the settings hash of
  P-R against P-R with `h0 = 0.05` (both valid): they differ. The old test stays as an ignored record.
- The decision rule then gives **partial** (R-Q missed). The registered gate run and the rest of the plan are unchanged;
  rule G's list of added tests becomes K, D1b, E, R2, N1, X1, X2 (the two ignored records are not run by the gate).

## Addendum 1: what was built and the local results (2026-12-17)

Commits: registration 54402fb05; code and tests 6df200e98; amendment 1 8b7ea4fe6; its tests 50fcf4dc1; rustfmt of the
touched files and the mutation patch (no change of behaviour) up to the head before this addendum. Release builds on
Windows, `CARGO_BUILD_JOBS=2`, the target folder in the scratch folder. Each run below was made once.

**Built** (D1 to D4 as registered): `crates/rcfd-api/src/dynmesh.rs` (the table and its schema, `remesher`,
`check_remeshing`, the `Remeshing` state of `DynMesh`, its branches in `compressible_geometry` and `layer_event`; the
enumeration of `deformation` gains `remeshing`); `crates/rcfd-api/src/sim.rs` (one guarded `box_3d` arm, 5 lines);
`docs/case-schema.md` (the `deformation` row and two rows of the table); the two test files and
`crates/rcfd-api/tests/remeshing_tree_f305.mutation.patch`. `comp.rs`, `rcfd-mesh` and `rcfd-fv` are not edited.

| Check | Limit | Measured | Verdict |
| --- | --- | --- | --- |
| X1 (c1) `rcfd run` against in-process, cells, topology | `<= 1e-12`; equal; changed | 0, 0, 0 (3183 steps); 1231 = 1231; changed | met |
| X2 (c1) `rcfd validate` locates `h0` | exit 3, path, line | exit 3, `line 34: dynamic_mesh.remeshing.h0` | met |
| K (c2) the mesh is M0 | as stated | `aaf8f4c36f6446e4`, 1711 cells, content hash and point bits equal, patches in order; `h0 = 0.05`: 1219 cells | met |
| D1 (c2, c3) | as stated | defective set-up (amendment 1) | record |
| D1b (c2, c3, amendment 1) | as stated | 80 cells, equal to `box_mesh` bit for bit; no `remeshing` key; settings hashes differ with `h0` | met |
| H1 (c3) `case_hashes_w48u` unedited | pass | pass | met |
| BH (c3) `baseline_hashes` unedited | pass | 3 passed, 1 ignored (as before) | met |
| R-eq | `<= 1e-12` | 0 in `rho`, `p`, `u`, time; 7799 steps with equal cell counts | met |
| R-A1 | `abs <= 2e-2` | 2.352e-4 | met |
| R-B4 | `>= 5` | 258 | met |
| **R-Q** | `>= 0.2` | **0.1404** (after steps 0.1404 at `t = 2.870`; after events 0.1470 at `t = 2.844`, from R2) | **missed** |
| R-B2s | `<= 1e-13` | 5.20e-15 | met |
| R-B3 | `<= 1e-13` | 4.66e-15 | met |
| E (E1 to E11) | each path named | all 12 inputs located | met |
| N1 (control) | `< 4` | `t = 1.2995` (mean ratio 0.2000, 2454 steps) | held |
| `case_schema_page`, `docs_site` | pass | pass | met |

**Diagnosis of R-Q (reading, no tuning).** The minimum after the events alone is 0.147, so the event procedure itself
leaves cells below 0.2: M7 accepts a collapse whose cells are no worse than `min(q_collapse, before)` and an improvement
only when it raises the cavity's minimum, so a cell that the faster piston (four times ADR 0215's speed) has pressed
below 0.2 between two events can stay there. The tree is not the cause: it equals the library run bit for bit. This is
a property of ADR 0215's remesher at `T = 4`; the follow-up in the proposal file asks for it.

**Mutations** (each applied alone to the worktree file, the named test run once, the file restored and compared byte for
byte; deviation: the registration said a scratch copy).

| Id | Must fail | Result |
| --- | --- | --- |
| MU1 (committed) | K | failed: 1667 cells, content hash `70edc085d185b305` |
| MU2 | R-eq or R-B2s | failed: R2 panicked in `remesh::remap` (index of the old volumes) |
| MU3 | R-eq | failed: R2, cell count after every step (59.5 s) |
| MU4 | R-eq | failed: R2, cell count after every step (16833 s: without events the tree ran on with small steps) |
| MU5 | E | **not caught**: `build_mesh` refuses `h0 <= 0` at the same path (`remesher`), so E still locates it |
| MU6 | D1 (D1b) | failed: D1b panicked parsing (the table is no longer optional) |

Deviations: the first run of the mutation script was stopped by a session refresh while MU1 was building and was then
running beside a second copy; its interleaved results were discarded, my own processes of it were stopped, the file
was restored from git, and MU3 to MU6 were run again alone (the table above). `cargo fmt -p rcfd-api --check` cannot
run on this machine (os error 206, the command line of rcfd-api's targets); `rustfmt --edition 2021 --check` on the four
touched Rust files is clean, and the gate's fmt step runs per package.

Decision so far: **partial** (R-Q missed; MU5 not caught). The registered gate run follows in addendum 2.

### For the lead: roadmap entries

> status: partial

> ADR 1165, 2026-12-16, partial: dynamic_mesh.deformation = "remeshing" with the optional table [dynamic_mesh.remeshing] (generator = "tetrahedral", h0) runs ADR 0215's remesher on the tetrahedral box_3d mesh in a transient compressible case from the library and from rcfd run; existing case hashes unchanged; the smallest mean ratio fell to 0.140 against 0.2 with the stroke T = 4.

> gap: Missing after ADR 1165: the cell quality threshold of F-247 (mean ratio >= 0.2) under a faster stroke: with T = 4 the remesher leaves cells at 0.140 after steps and 0.147 after events (F-247 measured 0.241 with T = 16); the Studio inventory rows of the new keys wait for the maintainer.

> follow-up: "Local remeshing keeps the mean ratio above 0.2 on a fast piston stroke", deps F-305; acceptance as in `docs/roadmap/proposals/1165-F-305.json`.

## Amendment 2 (2026-12-17, before the registered gate run)

`python scripts/process_report.py --check` names the row N1 of the table of checks: its kind "negative control" is not
one of the four of rule 14. Its kind is **code verification (negative control)**; nothing else of N1 changes. The table
cannot be edited (rule 18) and has a column "kind", so the script does not read a later "| Id | Kind |" table; the row
needs the lead's line `docs/adr/1165-f305-registration-remeshing-in-the-case-tree.md: N1 (control)` in the exceptions
file `registration-kind` (as for ADR 1034's rows). The other failure the script names, `docs/adr/index.md` not
current, is a generated file left to the lead (rule 9).

## Addendum 2: the registered gate run and the decision (2026-12-17)

Run **49950322709** (`gate.yml`, windows-latest, shards=4) on bb9678513 (`bb967851328a4c18b9511d968aca932fedf571f0`),
made once, read from its jobs and its four `gate-windows-latest-*` artifacts. The branch `gate/f305-remeshing-in-case-tree`
was deleted from origin after the run was read.

- Every job succeeded (fmt, clippy, the test steps of shards 1 to 4, the feature-isolation step). The test logs add up
  to 6934 passed, **0 failed**, 1936 ignored.
- The failed set is empty, and so is the base's (49811001639), so no failed test lies outside the base's. For information
  only, main's red run 49646095945 failed among others `b_m_the_record_of_main`,
  `view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn` and `z3c_solid_files_accepted_and_no_violation`. All three
  pass here.
- This work's tests in the logs: `k_remeshing_mesh_is_the_m0_of_adr_0215`, `d1b_without_the_table_the_case_is_unchanged`,
  `e_located_errors`, `r2_remeshed_piston_through_the_tree_equals_the_library_run`,
  `n1_without_events_the_mesh_degrades_before_full_compression`,
  `x1_remeshed_piston_through_the_binary_equals_the_in_process_run` and `x2_validate_locates_h0_with_its_line_number`
  are `ok`. The records `d1_without_the_table_the_case_is_unchanged` and
  `r_remeshed_piston_through_the_tree_equals_the_library_run_known_miss` are `ignored`.
- H1 (`case_hashes_w48u`) and `baseline_hashes` ran in the gate unedited and passed.

**Rule G: met.**

**Decision by the registered rule: partial.** c1, c2 and c3 hold, as do the defaults (D1b, H1, BH), R-eq and every
other limit except R-Q. Two things keep it from done. R-Q was missed: the smallest mean ratio was 0.1404 against 0.2,
diagnosed in addendum 1 as a property of ADR 0215's event procedure under the stroke `T = 4`. MU5 was not caught: the
refusal of `h0 <= 0` has a second guard in `build_mesh` at the same path.

**The Studio inventory (not edited; for the maintainer's word at the merge).** The rows below are written in the form of
the existing rows of `apps/studio-web/capabilities/inventory.json`. They were not produced by `npm run capabilities`. One
row changes:

    {"id":"case:dynamic_mesh.deformation","kind":"case_key","source":"settings.schema","type":"string","enum":["rigid","smoothing","layering","remeshing"]},

Two rows are added, after `case:dynamic_mesh.force_reports.wall_pressure` in the sorted order:

    {"id":"case:dynamic_mesh.remeshing.generator","kind":"case_key","source":"settings.schema","type":"string","enum":["tetrahedral"]},
    {"id":"case:dynamic_mesh.remeshing.h0","kind":"case_key","source":"settings.schema","type":"number"},

The counts change from `case_key` 961 to 963 and `total` 1397 to 1399.

**The process report.** It keeps two failures:
- the row N1 of the table of checks, whose text starts `N1 (control)` and whose kind cell is "negative control". The
  lead leaves it for the parser fix F-1198 (amendment 2);
- `docs/adr/index.md` not current (generated, the lead's).

Actual size: partial; 0 further registrations; 1 heavy run (the gate), plus MU4's 4.7-hour local run; 2 questions (Q1,
the inventory; Q2 below); about 450000 bytes read.

## Open questions for the maintainer (addendum)

- **Q2. R-Q on a fast stroke.** Options:
  - (a) the follow-up item of the proposal file: improve the remesher so that the mean ratio stays at or above 0.2 at
    `T = 4`;
  - (b) accept F-305 at the limit of F-247's own run (`T = 16`).

  Recommendation (a): the threshold is F-247's acceptance, and the wiring passes everything else.

## Amendment 3 (2026-12-17): the Studio inventory, by the maintainer's standing approval

The maintainer gave a standing yes on 2026-12-17, relayed by the lead, for additive Studio inventory rows and appended
enumeration values. This settles Q1. After merging origin/main 1882df0c9, `npm run capabilities` was run with the
engine built from the merged head (`RCFD_BIN` pinned to it). The regeneration is its own commit, and its diff is
additive only:

- `case:dynamic_mesh.deformation`: the `enum` gains `"remeshing"` at the end;
- two rows are added: `case:dynamic_mesh.remeshing.generator` (string, enum `["tetrahedral"]`) and
  `case:dynamic_mesh.remeshing.h0` (number);
- the counts: `case_key` goes from 967 to 969 and `total` from 1403 to 1405. On main these were 967 and 1403, not the
  961 and 1397 of addendum 2.

The same command also rewrites `docs/studio-coverage.md`. Its diff touches only the counts: 967 to 969, 1403 to 1405,
and `dynamic_mesh` 48 to 50.

No other row changed, no limit or check of this ADR changed, and F-305 stays partial as decided in addendum 2.

## Amendment 4 (2026-12-17): the merge of main at d027a269d, and the kind of N1

Main moved to d027a269d (batch 6). Its commit 12a354e91 (F-1065, ADR 1232) moved the rigid and smoothed motion of
`crates/rcfd-api/src/dynmesh.rs` onto `rcfd_fv::motion_mesh`. The merge of d027a269d into this branch (d0e7c4afa)
met in two places of that file:

1. The `use rcfd_mesh::motion::...` line. Main reduced it to `{moved_mesh, patch_points}`, because `mat_vec` and
   `rotation_matrix` left the file with the motion. This branch had kept the old line and added three lines below it
   (`rcfd_mesh::remesh`, `rcfd_mesh::surface::box_surface` and `rcfd_mesh::tetmesh`). The resolution takes main's line and
   keeps the three added lines.
2. `DynMesh::from_case`, after the layer stack. Main removed the `let integrator = ...` there, because it now builds the
   integrator earlier, at the drive. This branch had added the `let remeshing = ...` block (ADR 1165 D3) just above that
   line. The resolution keeps this branch's block and drops the moved `let integrator`, so main's earlier definition
   is the only one.

Everything else in the file merged without conflict. `compressible_geometry` keeps its remeshing branch between the
layer stack and the moved points. The moved points now come from main's `self.tech.mesh0`. `layer_event` keeps its
remeshing branch first. No line of either side's behaviour was dropped.

For `apps/studio-web/capabilities/inventory.json` and `docs/studio-coverage.md`, the merge took main's side. Both were
then regenerated on the merged build, as amendment 3 describes.

The kind of the row N1 is given here in a table below the table of checks, as `scripts/process_report.py` reads it
(ADR 1145). It replaces the exceptions line that amendment 2 asked for:

| Id | Kind |
|---|---|
| N1 (control) | code verification [negative control] |

No limit, check or decision of this ADR changed. F-305 stays partial, as decided in addendum 2.

## Addendum 3: the gate run on the merged head (2026-12-17)

Run 50063809712 is gate.yml on windows-latest with four shards, on head ebd8778d1. Its head is the merge of main
d027a269d with amendment 4. All four shards and the jobs `decide` and `complete` ended in success. The test logs of
the four shards hold 7179 passed, 0 failed and 1996 ignored. The failed set is empty, as is that of the base run
49811001639, so rule G is met.

This work's seven tests are ok in the logs:

- in rcfd-api: K, D1b, E, N1 and R2;
- in rcfd-cli: X1 and X2.

The two ignored records, `d1_...` and `r_..._known_miss`, are listed as ignored. The gate branch was deleted after the
run was read.

Main then moved to 45e1d6801 (batch 7), which was merged as fb5e3a800. Of the two generated files, inventory.json
merged without conflict and studio-coverage.md conflicted. Main's side was taken for both, and both were regenerated
on that merge's build, under amendment 3. No second gate was run, on the lead's word. The decision of addendum 2
stands: F-305 is partial.
