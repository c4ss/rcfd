# ADR 1111: F-1030 registration: the case key mesh.interfaces, a frozen non-conformal rotor-stator join of a mesh file or recipe

Status: **REGISTERED 2026-12-16, written before any code of F-1030 and before any run of its checks.** Before this text
nothing of F-1030 was compiled or run: the files under "What was read" were read, the branch was at 862fa34c4 (the brief's
commit, the fixed base of this work), and the free commit memory was 45 GB. Results go in the addenda at the end; nothing
above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1030-named-interface-pairs.md` ([the brief](briefs/f1030-named-interface-pairs.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1030-named-interface-pairs`,
based on 862fa34c4. Scratch folder `E:/projects/cfd/w49i-work/f1030-named-interface-pairs-scratch`, with
`CARGO_TARGET_DIR` its `target`, `CARGO_BUILD_JOBS=2`, and `TMP` and `TEMP` its folder `tmp`.

Size (agent): partial; 1; 0; 2; 330000

## The item

The acceptance of F-1030, read from `docs/roadmap.json` by a script, in clauses:

- **a1** An optional named table `mesh.interfaces.<name>` {rotor_zone, rotor_patch, stator_patch, origin, axis} splits a
  mesh file or recipe of two disconnected blocks into the rotor block (the cells of rotor_zone) and the stator block and
  joins the two patches through the frozen cylindrical join `annulus_3d_cylindrical_interface` uses, with ADR 0112's
  70-degree non-orthogonality refusal.
- **a2** Blocks that share nodes on the interface are refused with a located message.
- **a3** The generator's two blocks written to one file with zone rotor and joined by the key give the generator's joined
  mesh (face areas and centres and cell volumes to 1e-12) and its frozen steady run within a limit registered before the
  run.
- **a4** An axis other than +z is checked on the same mesh turned by a rotation.
- **a5** The schema golden gains only the new keys; that golden edit is additive and needs the maintainer's approval.
- **a6** Every limit not stated here is registered before the run; every new key is optional, a case without it keeps its
  bits and its case hash, and generator meshes give identical results.

The entry lists F-114 (done), F-126 (partial) and F-1027 (done) as dependencies; the brief issues the item with F-126
unmet, on the maintainer's instruction of 2026-12-16, because the frozen cylindrical join it uses exists today.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, before any other work. The roadmap entries of F-1030, F-114,
F-126, F-1027, F-1029 and F-1031 (by a script). The passages of the ADRs that name F-1030:
[ADR 0932](0932-scoping-proposal-named-mesh-regions-and-region-setup-from-the-mcp-server.md) lines 147 to 250 (the key
`interface-pair-case-key`; its risk "Two blocks from one file": splitting by cell zone is new library work, and a mesh
whose blocks share nodes is refused, not joined) and its answer Q8 (`mesh.interfaces` under `mesh`);
[ADR 0941](0941-solved-region-motion-connectors-and-setup-diagnostics-scoping-record.md) lines 224 to 230 and 279 to 286;
[ADR 0942](0942-retiring-the-mesh-generator-enumeration-build-tools-feature-toggles-and-region-roles-plan.md) lines 86 to
90, 122 to 126, 175 to 182, 299; ADR 0989 lines 229 to 235; ADR 1007 lines 279 to 284. The sibling registration
[ADR 1021](1021-f1029-registration-mesh-periodic-pairs-case-key.md) in full (the form, the optional named collection of its
D2, the place of its `apply` in `build_untransformed_mesh`, its K1 and K2, its two amendments of the format command on this
machine).

At 862fa34c4: `crates/rcfd-api/src/periodic_pairs.rs` in full; `crates/rcfd-api/src/sim.rs` lines 430 to 830
(`cylindrical_interface_mesh`: the blocks, `join_non_conformal_cylindrical(&a, "outer", &b, "inner", [0; 3], [0, 0, 1],
1e-8)`, `add_cell_zone("rotor", 0..b_cell_offset)`, then `interface_non_orthogonality(.., 70.0)` refused at
`mesh.r_interface` with `"{q.message()}; mesh.isotropic_interface = true sizes them"`; `cylindrical_interface_blocks`:
`annulus_3d(nx, ny, nz, r_in, r_if, lz, 0, ga)` and `annulus_3d(nxr, nyr, nzr, r_if, r_out, lz, 0, gb)` with `ga, gb =
Expansion(g), Expansion(1/g)`; the file branch of `build_untransformed_mesh`, which ends in `periodic_pairs::apply`);
`crates/rcfd-mesh/src/non_conformal.rs` lines 1 to 60, 270 to 390, 690 to 840 (the join: cells of A first, B's shifted by
`b_cell_offset`; boundary patches of one name in both merged, the two interface patches removed; cell zones merged by name
with B's ids shifted; face zones and periodic data dropped; the cylinder chart's first basis vector `e1` is the unit part of
`[1, 0, 0]` normal to the axis when `|axis_x| < 0.9`; the constant `CYLINDRICAL_INTERFACE_MAX_NON_ORTHOGONALITY_DEG = 70.0`;
`interface_non_orthogonality` and `InterfaceOrthogonality::message`); `crates/rcfd-mesh/src/mesh.rs` lines 1 to 300
(`MeshTopology`, `Mesh::from_topology`, `from_face_lists`, `polygon_geometry`) and the list of public functions;
`crates/rcfd-mesh/src/gen.rs` lines 615 to 690 (`annulus_3d`: patches `inner`, `outer`, `zmin`, `zmax`, all walls, through
`Mesh::from_cell_faces`); `crates/rcfd-io/src/native_mesh.rs` lines 1 to 125 and 745 to 830 (`write_file`, `read_file`,
bit-exact; `mesh_differences`); `crates/rcfd-io/src/recipe.rs` lines 1 to 30 (the `cylinder` selector on cell centres);
`crates/rcfd-api/tests/cylindrical_interface_w44b.rs` in full (mesh K2 through the tree, C2, T1 to T5);
`crates/rcfd-api/tests/periodic_pairs_f1029.rs` lines 1 to 200, 365 to 392, 628 to 726; `crates/rcfd-api/tests/rules_w19c.rs`
lines 489 to 604 (E2 evaluates every string literal of a test source holding `[mesh]` or `generator` unless it contains
`{}`, `{n}`, `{nx}` or `{{`); `docs/case-schema.md` lines 804 to 836; `apps/studio-web/tests/support/capabilities.ts` lines
85 to 140 (`schemaLeaves`, the leaf walk behind the inventory) and the head and `case:mesh.` rows of
`apps/studio-web/capabilities/inventory.json` (115 rows `case:mesh.`, the `mesh.periodic_pairs` rows present, so the
inventory holds F-1029's keys); `crates/rcfd-api/src/service.rs` lines 516 to 525 (`settings.schema` returns
`case_schema().to_json_schema()`); `.github/workflows/gate.yml` lines 1 to 150; `docs/process/tolerances.md` rows 15 to
24; [ADR 0112](0112-wave44b-cylindrical-interface-preflight-sizing-case-tree.md) lines 7, 36, 82 to 112 (the 70-degree
limit: the smallest diverging angle of ADR 0109, 72.7 deg, rounded down; K2 at 48.7 deg); [ADR 0109](0109-wave43b-cylindrical-rotor-interface-sector.md)
lines 10, 198 to 233 (mesh K2 and case C2).

**The base run.** The brief names run 49646095945 at c7260ba40 as the base. Its four shards' `gate-*` artifacts were read
(test logs): failed tests `b_m_the_record_of_main` (shard 1), `view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn` and
`z3c_solid_files_accepted_and_no_violation` (shard 3), `z3c_solid_files_accepted_and_no_violation` (shard 4); shard 2
green. `git diff --stat c7260ba40 862fa34c4` names only documents, so the code under test is the same.

No outside source: the split is a renumbering of the cells, faces and points of a mesh, and the join, the pre-flight and
the turned mesh's map (a rotation about x by an angle t: (x, y, z) to (x, y cos t - z sin t, y sin t + z cos t), then a
shift) are the library's own or first principles. No reference value is cited (rule 4).

## Design

**D1. The table** `mesh.interfaces`, appended as the last field of the `mesh` object (after `periodic_pairs`), a
`Schema::named` collection made optional (as ADR 1021 D2), so it is absent from the data, text and hash of every case that
does not write it. Each entry `mesh.interfaces.<name>`:

| Key | Schema | Meaning |
|---|---|---|
| `rotor_zone` | string, default empty | the cell zone of the rotor block; every other cell is the stator block |
| `rotor_patch` | string, default empty | the rotor block's interface patch |
| `stator_patch` | string, default empty | the stator block's interface patch |
| `origin` | list of lengths, unit m, default empty (the origin) | a point of the interface cylinder's axis |
| `axis` | list of numbers, default empty | the cylinder's axis, any length but zero (required) |

Coordinates are those after `mesh.scale` and the periodic pairs of `mesh.periodic_pairs`, before `[mesh.transform]`.

**D2. Settings checks** (`crates/rcfd-api/src/mesh_interfaces.rs`, `check`, added to `Case::semantic_errors` after
`periodic_pairs::check`, so they refuse at parse), for each entry, at `mesh.interfaces.<name>` or its field:
`mesh.source` is `file` (a generator joins its own blocks); `rotor_zone`, `rotor_patch`, `stator_patch` set;
`stator_patch` not `rotor_patch`; `axis` three finite numbers not all zero; `origin` empty or three finite numbers.

**D3. The split and join before the run** (`mesh_interfaces::apply(case, mesh)`), called in the file branch of
`build_untransformed_mesh` on the result of `periodic_pairs::apply`, for a mesh file and a recipe alike; without the table
it returns its argument. For each entry in name order, refused at the path named:

1. `rotor_zone` is a cell zone of the mesh (else at `.rotor_zone`, listing the zones), with at least one cell and not
   every cell (else at `.rotor_zone`); `rotor_patch` and `stator_patch` are patches of the mesh (else at the key, listing
   the patches).
2. No patch of the mesh is periodic (kind `Cyclic`, a partner or a rotation), else at the entry naming the patch: the join
   does not carry periodic data, and a sector pair is not covered.
3. No node is shared: a point used by a face of a rotor cell and by a face of a stator cell. Else refused at the entry with
   "the rotor block (cell zone '<z>') and the stator block share <n> nodes, the first at (<x>, <y>, <z>): the blocks are
   connected; an interface pair joins two disconnected blocks (a conformal interface is not joined)", numbers by `{:e}`.
4. Every face of `rotor_patch` belongs to a rotor cell and every face of `stator_patch` to a stator cell, else at the key
   ("face <i> of '<p>' belongs to the stator block" or "rotor block").
5. The split: block A of the rotor cells and block B of the stator cells, each with its cells, its internal faces and its
   points in the mesh's order (renumbered), its boundary faces grouped by patch in the mesh's patch order (each patch's
   faces in order, patches with no face of the block left out), its cell zones (the ids in the block; empty parts left
   out), no face zones, no periodic data; `Mesh::from_topology`.
6. The join: `join_non_conformal_cylindrical(&A, rotor_patch, &B, stator_patch, origin, unit(axis), 1e-8)`, the
   generator's call with the key's axis and origin; an error of the join is refused at the entry with its text. The cell
   zones of A and B are merged by the join, so the rotor zone is the first cells, as the generator's `rotor`.
7. The pre-flight of ADR 0112: `interface_non_orthogonality(&m, &report.interface_faces, 70.0)`; when it exceeds, refused
   at the entry with `q.message()` (the generator's message without its remedy "mesh.isotropic_interface = true sizes
   them", a key the file form does not have).

A file whose two blocks are written as the generator's blocks, block by block, splits into those blocks with renamed
interface patches, so the join runs the same operations on the same numbers.

**D4. The page.** A section "Interface pairs of a mesh file" in `docs/case-schema.md` after the periodic pairs', naming
`mesh.interfaces` and `mesh.interfaces.<name>` and its keys in backticks (P1 and P2 of `case_schema_page.rs`), with no
fenced `toml` block.

**Edits to existing files, counted:** five, in five files: `crates/rcfd-api/src/lib.rs` one line
(`pub mod mesh_interfaces;`); `crates/rcfd-api/src/schema.rs` one field; `crates/rcfd-api/src/sim.rs` one (the file
branch's return through `apply`); `crates/rcfd-api/src/case.rs` one line (`check` in `semantic_errors`);
`docs/case-schema.md` one section. New files: `crates/rcfd-api/src/mesh_interfaces.rs`, the test file
`crates/rcfd-api/tests/mesh_interfaces_f1030.rs` (header `ADR 1111`, `F-1030`) and its mutation patch, and
`docs/roadmap/proposals/1111-F-1030.json`. No golden, hash table, `baseline_hashes.rs`, generator, library or solver file is
edited. The test's meshes are written by the test into a folder under the temporary directory. Every case text of the
test is a `format!` template holding `{}`, so `rules_w19c` E2 gains no case.

## The registered meshes and cases

- **G**, the generator mesh: `build_mesh` of `[mesh]` `generator = "annulus_3d_cylindrical_interface"`, mesh K2 of
  ADR 0109 as `cylindrical_interface_w44b.rs` writes it: nx 96, ny 6, nz 4, nx_right 70, ny_right 6, nz_right 6,
  grading 3.0, r_in 0.5, r_interface 0.75, r_out 1.0, lz 0.4.
- **a, b**, its blocks: `annulus_3d(96, 6, 4, 0.5, 0.75, 0.4, 0, Expansion(3.0))` and `annulus_3d(70, 6, 6, 0.75, 1.0,
  0.4, 0, Expansion(1/3.0))`, the generator's calls.
- **F**, one file of two blocks (`two_blocks(a, b)` of the test): the points of a then those of b; the internal faces of a
  then those of b (b's cells shifted); the patches `inner` (a's inner), `rotor_side` (a's outer), `stator_side` (b's
  inner), `outer` (b's outer), `zmin` and `zmax` (a's faces then b's), all walls; cell zone `rotor` = a's cells; written
  by `rcfd_io::native_mesh::write_file`. **F0**: F without the zone. **K_F**: `mesh.source = "file"`, `mesh.file` F,
  `[mesh.interfaces.stage]` rotor_zone `rotor`, rotor_patch `rotor_side`, stator_patch `stator_side`, origin [0, 0, 0],
  axis [0, 0, 1].
- **Q**: a recipe (form 1) on F0 with one step, a cell zone `rotor` by `cylinder` of radius 0.75 (the cells of a, whose
  centres lie inside r = 0.75, and none of b); K_Q as K_F with `mesh.file` the recipe.
- **X**, the turned file: F's mesh mapped by `gen::warp` with p to R p + t, R the rotation about x by 30 degrees
  (`(30f64).to_radians()`, c and s its cosine and sine), t = (0.3, -0.2, 0.1); K_X as K_F with `mesh.file` X, origin t,
  axis [0, -s, c] (R applied to +z). Its reference is `gen::warp(G, the same map)`. The axis has a zero x component, so the
  join's chart has `e1` = [1, 0, 0] = R e_x and its angles are those of G up to rounding.
- **C**, a conformal mesh: `annulus_3d(24, 4, 2, 0.5, 1.0, 0.4, 0, Uniform)` with cell zone `rotor` the cells whose centre
  lies at a radius below 0.75 (the two inner radial layers), written as a file; K_C as K_F with rotor_patch `inner`,
  stator_patch `outer`. Its blocks share the 24 x 3 = 72 points on r = 0.75.
- **M**, the mesh refused by ADR 0112 (T3 of `cylindrical_interface_w44b.rs`): blocks `annulus_3d(48, 8, 2, 0.5, 0.75,
  0.4, 0, Uniform)` and `annulus_3d(35, 8, 3, 0.75, 1.0, 0.4, 0, Uniform)` as one file the way of F; K_M; and its
  generator case (nx 48, ny 8, nz 2, nx_right 35, ny_right 8, nz_right 3, no grading).
- **S**, a sector with a periodic pair: the `annulus_3d_sector` mesh of ADR 1021 (nx 6, ny 4, nz 3, r_in 0.5, r_out 1.0,
  lz 0.5, sector_angle 40, grading 1.5) with zone `rotor` the cells below r = 0.75, written as a file.
- **C2**, the frozen steady run: case C2 of ADR 0109 as `cylindrical_interface_w44b.rs` writes it (Taylor-Couette,
  nu 0.1, inner wall turning at 1 rad/s, MRF at 1 rad/s about +z on the cell zone `rotor`, simplec, linear upwind,
  `face_flux`, one non-orthogonal corrector), 100 iterations (`Simulation::run(100)`).

The geometric difference of two meshes of equal counts, per quantity, by position: face centres and cell centres, the
largest absolute difference over r_out = 1.0; area vectors and volumes, over the largest value of the reference. The
relative difference of two runs, per quantity (ux, uy, uz, p, the face flux): the largest absolute difference over the
largest absolute value of the reference run.

## Checks

All in `crates/rcfd-api/tests/mesh_interfaces_f1030.rs` unless named otherwise; each test prints its numbers and `met` or
`MISSED` per row before its one assertion. No row is of kind validation: the item claims no agreement with a measured case.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| J1 | a1, a3 | `j1_the_key_joins_the_two_blocks_of_one_file_as_the_generator`: `build_mesh(K_F)` is a result; points, faces, internal faces and cells counted equal to G's; the four geometric differences against G; its cell zones equal G's; `mesh_differences` against G printed | counts equal; each difference at most 1e-12; zones equal | the acceptance (a3) | 0 | unbounded (estimate 0) | code verification |
| J2 | a1 | `j2_the_key_on_a_recipe`: `build_mesh(K_Q)` against G as J1 | as J1 | the acceptance (a1, "mesh file or recipe"; a3) | 0 | unbounded | code verification |
| X1 | a4 | `x1_an_axis_other_than_z_on_the_turned_mesh`: `build_mesh(K_X)` against `warp(G)`: counts and the four geometric differences | counts equal; each at most 1e-12 | the tolerance table, row "Same discrete problem by two routes" (1e-12 where only rounding separates) | 1e-15 | 1e3 | code verification |
| S1 | a3 | `s1_the_frozen_steady_run_on_the_joined_file`: C2 with G's mesh section and with K_F's, 100 iterations each: the relative difference of ux, uy, uz, p and the face flux; iteration counts equal; no failure | each at most 1e-12; counts equal | the tolerance table, row "Same discrete problem by two routes" (1e-12 where only rounding separates) | 0 | unbounded | code verification |
| R1 | a2 | `r1_blocks_that_share_nodes_are_refused_with_the_place`: K_C refused by `build_mesh` and by `Simulation::new` at `mesh.interfaces.stage`; the message's count of shared nodes; the radius of its place | refused at that path by both; count 72; the radius 0.75 within 1e-12 relative | the acceptance (a2); the tolerance table, row "Same discrete problem by two routes" (1e-12) | 72; 1e-16 | 1e4 | code verification |
| R2 | a1 | `r2_the_70_degree_refusal_is_the_generators`: K_M refused by `build_mesh` at `mesh.interfaces.stage`; M's generator case refused at `mesh.r_interface`; the generator's message equals the key's message followed by "; mesh.isotropic_interface = true sizes them" | both refused; text equal | the acceptance (a1, "with ADR 0112's 70-degree non-orthogonality refusal") | equal | 1 | code verification |
| R3 | a1 | `r3_refusals_are_located`: each refused at its path with the named text: (a) the key on G's generator case, at parse, at `mesh.interfaces.stage`, "file"; (b) rotor_zone `rotr` on K_F, at `.rotor_zone`, naming `rotor`; (c) rotor_patch `nope`, at `.rotor_patch`, naming `rotor_side`; (d) stator_patch equal to rotor_patch, at parse, at `.stator_patch`; (e) axis [], at parse, at `.axis`; (f) the two patches swapped, at `.rotor_patch`, "stator block"; (g) F with a zone `every` of all cells as rotor_zone, at `.rotor_zone`, "every cell"; (h) S with the key (rotor_patch `inner`, stator_patch `outer`), at `mesh.interfaces.stage`, naming `theta_min` | 8 of 8 | the acceptance (a1, a2); rule 16 | 8 of 8 | 1 | code verification |
| K1 | a5, a6 | `k1_the_json_schema_lists_the_optional_table`: in `case_schema().to_json_schema()`, `mesh.properties.interfaces` has `x-rcfd-optional` true and `x-rcfd-named-objects` true; its entry has exactly the five keys of D1 with types string, string, string, array, array; `mesh.required` does not name it and is the list of the other non-optional fields; the data of `Case::new()` and of G's case hold no `interfaces`, and their `to_toml` holds no `mesh.interfaces` | every item | the acceptance (a5, a6) | as stated | 1 | unchanged default output |
| K2 | a5 | `k2_the_inventory_gains_only_the_five_keys`: the leaf walk of `schemaLeaves` (capabilities.ts lines 89 to 116) over `case_schema().to_json_schema()`, as pairs (`case:<path>`, type), against the `case_key` rows of the committed `apps/studio-web/capabilities/inventory.json` | live minus committed is exactly `case:mesh.interfaces.*.` axis (array), origin (array), rotor_patch (string), rotor_zone (string), stator_patch (string); committed minus live is empty | the acceptance (a5); rule 3 (additive golden edit) | as stated | 1 | unchanged default output |
| NC1 | a3 | `nc1_the_comparison_sees_a_different_mesh`: J1's geometric differences of `build_mesh(K_F)` against the generator mesh of K2 with r_interface 0.76 (equal counts) | the counts equal and the largest difference above 1e-12 | rule 16 (a negative control) | about 1e-2 | 1 | code verification |
| D1 | a6 | in the registered gate run's test logs: `case_hashes_w48u`, `baseline_hashes`, `cylindrical_interface_w44b`, `periodic_pairs_f1029`, `case_schema_page`, `rules_w19c` (E2) and `docs_site`, each test `ok` | every non-ignored test of those files `ok` | rule 3; the acceptance (a6) | ok | 1 | unchanged default output |
| GR | all | the registered gate run (below) | every test of `mesh_interfaces_f1030` `ok` in the test logs; its failed tests a subset of the base run's three | the brief (task 4) | met | 1 | unchanged default output |
| N1 | a6 | `git diff --stat 862fa34c4 <head>` names only this ADR, the five files of D1 to D4, `mesh_interfaces.rs`, the test file, its patch and the proposal; the committed patch passes `git apply --check` at the head without its first line | none else; applies | rules 2, 3 and 9; the brief (files owned) | none else; applies | 1 | unchanged default output |

The fixed commits of N1 are 862fa34c4 and this work's head, never `origin/main` (the brief). R1, R2, R3 and NC1 are the
negative controls. K2 makes no edit of the golden: the lead re-records it with the maintainer's word (rule 3, question 1).
A failed test of the gate outside the base's three is this work's miss until shown otherwise, with the evidence.

**The registered runs.** Locally, each command once, in the worktree, with the environment above, before the gate:

0. `cargo check -p rcfd-api --tests`; `python scripts/fmt_check.py rcfd-api` (the repository's batched form of `cargo fmt
   -p rcfd-api --check`, which stops on this machine with os error 206, ADR 1021 Amendment 1); `cargo clippy -p rcfd-api
   --all-targets -- -D warnings`;
1. `cargo test -p rcfd-api --release --test mesh_interfaces_f1030 -- --test-threads=1 --nocapture` (J1, J2, X1, S1, R1
   to R3, K1, K2, NC1: the measured numbers);
2. the mutations below, each once;
3. N1, then `python scripts/roadmap_proposals.py check --start 1184 docs/roadmap/proposals/1111-F-1030.json` and
   `python scripts/process_report.py --check`.

On GitHub, once, on the final head: `git push origin HEAD:refs/heads/gate/f1030-named-interface-pairs`; `gh workflow run
gate.yml --ref gate/f1030-named-interface-pairs -f os=windows-latest -f shards=4`; waited for in the background; its jobs,
`gate-*` artifacts and logs read; then `git push origin --delete gate/f1030-named-interface-pairs`. Each check row is met
when step 1 meets it and the gate's test log shows its test `ok`; a disagreement between the two is reported as a miss.

## Negative controls and mutations (rule 16)

R1, R2, R3 and NC1 above. Each mutation is applied alone to a `git archive` copy of the code's commit in the scratch folder
by an exact text replacement, compiled, then the named test run once; each must fail.

| Id | Mutation | Reach | Must fail |
|---|---|---|---|
| MU1 (committed) | the join is called with the axis [0, 0, 1] in place of the key's axis | a turned interface is joined about the wrong axis | X1 |
| MU2 | the shared-node check (D3 step 3) is skipped | connected blocks reach the join | R1 |
| MU3 | the pre-flight (D3 step 7) is skipped | a 72-degree interface is accepted | R2 |
| MU4 | a block's patches are taken in the reverse of the mesh's patch order | the joined faces are ordered unlike the generator's | J1 |
| MU5 | `interfaces` is not made optional in the schema | every case's data holds `interfaces = {}` | K1 |

MU1 is committed as `crates/rcfd-api/tests/mesh_interfaces_f1030.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release -p rcfd-api --target-dir target/mutation --test mesh_interfaces_f1030
x1_an_axis_other_than_z_on_the_turned_mesh`.

## Decision rule

**Done** for F-1030 if every check J1, J2, X1, S1, R1 to R3, K1, K2, NC1, D1, GR and N1 holds in its registered run with
no amendment, the defaults are bit-identical and each mutation MU1 to MU5 is caught by a registered check. **Partial**
otherwise. A miss is recorded with its number and its diagnosis, kept as an ignored `*_known_miss` record with its limit
(rule 2). The golden edit of K2 is not made on the branch; it waits for the maintainer's word at the merge and does not
decide the outcome. F-1030 is done only when its whole acceptance is met.

## Not covered

The key on generator meshes (refused, R3 (a)). Sector interface pairs and meshes with periodic patches (refused, R3 (h)):
the periodic join of `annulus_3d_sector_cylindrical_interface` (F-711) is another join. Sliding on a named interface
(F-1031). Conformal interfaces (refused, R1). Interfaces other than a cylinder about the axis (the join's own limit). Face
zones of the file are not carried by the split (the join drops them too). Several entries are made in name order, each on
the mesh joined by the ones before; no check runs more than one. The Studio's unit tests (`npm test`), which hold the golden
of K2, are not run; K2 measures the same rows from the live schema. The steady run is not converged (100 iterations): S1
compares two routes to the same discrete problem, not a solution.

## Open questions for the maintainer

1. **The additive golden edit of K2.** (a) Approve it: the lead regenerates `inventory.json` and `docs/studio-coverage.md`
   with `npm run capabilities` at the merge (recommended: five added rows, the counts follow from them); (b) leave the
   inventory stale until a later regeneration. Not taken here (rule 3).
2. **Sector pairs.** The acceptance names the full-annulus join. (a) Keep sectors refused and leave them to the sector item
   of ADR 0942 (`sector-sliding-on-named-interface`) (recommended); (b) extend this key to the periodic sector join. A
   question of scope, so it is listed and not taken (rule 6).

## Amendment 1 (2026-12-16): the clippy miss of step 0 and its corrected run

Written after step 0 and step 1 ran once at 90e577ee3 (the code and the test file) and before the correction and its run.
Step 0 at 90e577ee3: `cargo check -p rcfd-api --tests` exit 0; `python scripts/fmt_check.py rcfd-api` exit 0;
`cargo clippy -p rcfd-api --all-targets -- -D warnings` exit 101, one error, `clippy::type_complexity` on the type written
for the patch list of `two_blocks` in `crates/rcfd-api/tests/mesh_interfaces_f1030.rs`. The miss stays a miss of the run at
90e577ee3. The correction names that tuple type by a `type` alias in the test file and changes nothing else; the corrected
run is the same clippy command, once, at the commit of the correction, followed by the same format command once. The full
gate runs clippy before its tests, so without the correction the registered run could not test this work. Step 1 ran at
90e577ee3 and is not run again locally: the correction does not change what any test computes; the gate runs every test at
the final head. No check row, limit, mutation or the decision rule is changed.

## Addendum 1: results (2026-12-16)

Registration 9ccbf6e5a; code and test 90e577ee3; Amendment 1 4f47214a1 and its correction 56f9f7697; the committed
mutation e7ee5021f. Step 0 ran at 90e577ee3 (check exit 0, format exit 0, clippy exit 101) and, after Amendment 1, clippy
and the format command once at 56f9f7697 (both exit 0). Step 1 ran once at 90e577ee3. The mutations ran once each on a
`git archive` copy of 90e577ee3. The registered gate is run 49809554737 at e7ee5021f (Windows, four shards); its fmt and
clippy steps passed on every shard.

| Id | Limit | Measured (step 1; gate) | Met |
|---|---|---|---|
| J1 | counts equal; each at most 1e-12; zones equal | counts [7296, 16780, 13984, 4824] both; 0, 0, 0, 0; zone `rotor` 2304 cells equal; `mesh_differences` 0 (printed); gate ok | met |
| J2 | as J1 | the same, through the recipe; gate ok | met |
| X1 | counts equal; each at most 1e-12 | points 7345 against 7296 (faces, internal faces, cells equal); the differences not computed; gate FAILED | **missed** |
| S1 | each at most 1e-12; counts equal | 100 and 100 iterations, no failure; ux, uy, uz, p, flux 0; gate ok | met |
| R1 | refused at the path by both; 72; 1e-12 | both refused at `mesh.interfaces.stage`; 72 nodes; place (0.75, 0, 0), radius 0.75 (relative 0); gate ok | met |
| R2 | both refused; text equal | key at `mesh.interfaces.stage`, generator at `mesh.r_interface` (face 298, 79.2 deg); text equal; gate ok | met |
| R3 | 8 of 8 | 8 of 8, each at its registered path; gate ok | met |
| K1 | every item | 6 of 6 rows; `mesh.required` 37 names; gate ok | met |
| K2 | exactly the five rows; none removed | live 966 rows, committed 961; added exactly the five; removed none; gate ok | met |
| NC1 | counts equal; above 1e-12 | counts equal; largest 4.987e-2; gate ok | met |
| D1 | every non-ignored test ok | `case_hashes_w48u` 1, `baseline_hashes` 3 (1 ignored as on main), `cylindrical_interface_w44b` 7 (3 ignored as on main), `periodic_pairs_f1029` 12, `case_schema_page` 2, `rules_w19c` 8 (1 ignored as on main), `docs_site` 2: all ok | met |
| GR | every test of the file ok; failed tests within the base's three | failed: `x1_an_axis_other_than_z_on_the_turned_mesh` (shard 1), `b_m_the_record_of_main` (shard 2), `z3c_solid_files_accepted_and_no_violation` (shard 3), `view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn` (shard 4); outside the base's three: X1 only | **missed** (by X1) |
| N1 | none else; applies | at e7ee5021f: this ADR, `case.rs`, `lib.rs`, `schema.rs`, `sim.rs`, `docs/case-schema.md`, `mesh_interfaces.rs`, the test file and its patch (the proposal follows with this addendum); `git apply --check` passes | met |
| step 0 | check, format and clippy clean | clippy exit 101 at 90e577ee3, exit 0 at 56f9f7697 after Amendment 1 | missed, then corrected |

**Diagnosis of X1** (a diagnostic test on the scratch copy, not committed): every one of the 49 extra points lies on the
interface cylinder r = 0.75 (mapped back to the unturned frame): 48 on its end edge z = 0 at angles of the merged
breakpoints (for example 10.03, 27.69, 30.36 deg), one at the angle seam theta = 0 (z = 0.0889); none is within 1e-9 of a
point of the generator's mesh, and the turned mesh has no near-duplicate points. The blocks the key hands to the join are
the generator's blocks turned point by point, so the difference is in the library join
(`crates/rcfd-mesh/src/non_conformal.rs`, not a file of this work): the hanging-node insertion on the interface's end edge
and at the chart's seam depends on a comparison that a rounding of about 1e-17 in the turned frame's axial and angular
coordinates flips. The key itself is axis-correct as far as R1 to R3, J1 and J2 show; the joined mesh of a turned
interface is not the turned generator mesh. X1 is not changed, ignored or run again (the brief); it stays a failing test
that records the miss until the join is made robust by a registration under F-1030 (rule 13).

Mutations, each alone on the copy of 90e577ee3, the named test run once:
- MU1 (committed) made X1 fail, by a refusal of the turned mesh (`build_mesh` failed, a panic at the test's line 85) in
  place of the count miss. X1 fails without the mutation too, so this catch shows a different failure, not a guard.
- MU2 caught by R1 (the split reached connected blocks and panicked in the mesh's validation).
- MU3 caught by R2 (the key accepted the 79.2-degree interface).
- MU4 caught by J1 (face centres 1.487, area vectors 1.399).
- MU5 caught by K1 (`x-rcfd-optional` null, 38 required names, `interfaces` in the data).

5 of 5 make their test fail; MU1's test fails unmutated.

Deviations: Amendment 1 (the clippy miss and its correction). The mutations were compiled in the scratch `target` folder
(registered: compiled, with no folder named). Not run locally: the D1 files and `docs_site` (the gate ran them). The
golden of K2 is not edited.

Shared files and public signatures changed: `crates/rcfd-api/src/sim.rs` one line of the file branch of
`build_untransformed_mesh` (the return through `mesh_interfaces::apply`); `schema.rs` one field of `mesh`; `case.rs` one
line of `semantic_errors`; `lib.rs` the new public module `rcfd_api::mesh_interfaces` (`TABLE`, `schema`, `names`, `check`,
`apply`). No library, generator or solver file.

Decision by the registered rule: **partial**. X1 (clause a4) missed with a diagnosed cause in the library join, GR missed
by X1, and the run has Amendment 1. Every other check holds, the defaults are bit-identical (K1, K2, D1), and 4 of 5
mutations are caught by a passing test.

Size (actual): partial; 1; 0; 2; about 380000.

## Open questions for the maintainer

1. **The additive golden edit of K2** (the registration's question 1). Options: (a) approve it, and the lead
   regenerates `inventory.json` and `docs/studio-coverage.md` at the merge (five rows `case:mesh.interfaces.*.` axis,
   origin, rotor_patch, rotor_zone, stator_patch; `case_key` 961 to 966, `total` 1397 to 1402); (b) hold the key back.
   Recommended: (a).
2. **Sector pairs** (the registration's question 2). Options: (a) keep them refused and leave them to
   `sector-sliding-on-named-interface` of ADR 0942; (b) extend this key. Recommended: (a).
3. **The X1 miss.** The fix is in `crates/rcfd-mesh/src/non_conformal.rs`, a shared library file outside this brief.
   Options: (a) a registration under F-1030 (rule 13) that makes the join's end-edge and seam insertion independent of
   the frame and re-runs X1 unchanged; (b) accept a +z-only key and narrow the acceptance. Recommended: (a); X1 already
   holds the check.

## For the lead: roadmap entries

> Status of F-1030: partial.

> Note: ADR 1111, 2026-12-16, partial: mesh.interfaces splits a mesh file or recipe of two disconnected blocks by rotor_zone and joins them by the generator's frozen cylindrical join with ADR 0112's 70-degree refusal; the generator's blocks in one file give its mesh and its 100-iteration frozen MRF run bit-equal, shared nodes and bad keys are refused at their paths; an axis other than +z missed (X1: the turned join has 49 more points, from the library join), gate run 49809554737.

> Gap: the join of a turned interface is not the turned generator mesh (X1 of ADR 1111: 49 extra hanging points on the interface's end edge and seam, from crates/rcfd-mesh/src/non_conformal.rs), to be fixed by a registration under F-1030 that re-runs X1 unchanged; the additive schema golden edit of the five mesh.interfaces keys waits for the maintainer.

The same entries are in `docs/roadmap/proposals/1111-F-1030.json`.

## Answers of the maintainer (2026-12-16)

Recorded as the lead sent them to this agent: question 3 taken at the recommendation (a), and question 2 at (a), on the
maintainer's standing instruction of 2026-11-26; question 1 (the golden edit) waits for the maintainer's word. The lead
gave this agent `crates/rcfd-mesh/src/non_conformal.rs` for the X1 fix only, with no public signature of the join changed.

## Registration 2 (2026-12-16): the X1 miss remedied under F-1030 (rule 13)

**REGISTERED 2026-12-16, written before any code of the fix and before any run of its checks**, at 2904cbfa7. Same rules
(`docs/process/agent-rules.md`, version 6), same brief, model and scratch folder. Size (agent): done; 0; 0; 0; 120000.

**The cause, measured.** On the scratch copy only, the join was instrumented (an `eprintln` behind an environment
variable for every point the overlap loop creates and every hanging point the edge split inserts) and called directly
on K2's blocks twice: as the generator calls it (axis +z), and with both blocks turned by X's map and the turned axis.
The extents and the merge distance are equal (`d` = 4.68042538318227879e-8 both). The overlap loop creates 512 new
points on the generator's input and 561 on the turned input; every one of the 512 has a counterpart within 1e-9 in the
561, and 49 of the 561 have none: the 49 extra points of X1. Each lies on a line where an edge of patch A and an edge of
patch B are collinear in the generator's frame: the end edges h = 0 and h = 0.4 and the common axial level h = 0.2 (A
has a level every 0.1, B every 0.0667), and the common angle theta = 0 (s = 0, at h = 0.0889, A face 0 and B face 70).
Examples: s = 1.31304956109790122e-1 (theta 10.031 deg), h = -7.11e-18, A face 2, B face 1; s = 3.62491460029591372e-1
(27.692 deg), h = 1.0675e-17, A face 7, B face 5; s = -2.19911485751285563 (-168.0 deg), h = 0, A face 51, B face 37.
Their s values are no vertex of either patch. The comparison is the Sutherland-Hodgman test of `clip_polygon`
(`non_conformal.rs` lines 244 to 261): `side(p)`, the signed distance of a vertex from the clip edge, decides inside by
`sc >= 0.0` and a crossing by `sp < 0.0`. On the generator's input the two collinear edges give `side` exactly 0 at every
vertex, so no crossing is made. On the turned input the chart coordinates carry roundings of about 1e-17, the two
collinear edges cross at a small angle, `side` takes both signs along the pair, and a crossing is made at the arbitrary
place where they cross; no registry point lies within `d` of it, so it becomes a new point and a hanging node of the
faces whose edges pass through it.

**The change (F1).** A crate-private `clip_polygon_within(subject, clip, eps)` in `non_conformal.rs`: `clip_polygon`
with every `side` value of size at most `eps` taken as 0 when `eps > 0` (when `eps` is 0 the value is untouched, so the
function is the old one bit for bit). `clip_polygon(subject, clip)` becomes `clip_polygon_within(subject, clip, 0.0)`,
so its other caller (`sliding_periodic.rs`) is unchanged. `join_impl` calls `clip_polygon_within(&sa, cb, d)`, `d` the
join's own merge distance (`tol` times the patch size, the distance at which the registry already takes two points as
one). A vertex within `d` of a clip edge is taken as on it; this is first principles, the same tolerance the join uses
for points. No public signature changes; no other file.

**Checks of Registration 2.**

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| X1 | `x1_an_axis_other_than_z_on_the_turned_mesh`, unchanged, as registered above | counts equal; each at most 1e-12 | the tolerance table, row "Same discrete problem by two routes" | 1e-15 | 1e3 | code verification |
| B1 | every other test of `mesh_interfaces_f1030`, unchanged | as registered above | ADR 1111's rows | met | 1 | code verification |
| B2 | in the gate: `case_hashes_w48u`, `baseline_hashes`, `cylindrical_interface_w44b`, `periodic_pairs_f1029`, and every existing test file that reaches the join (`git grep -l "join_non_conformal\|cylindrical_interface\|channel_2d_interface\|annulus_3d_interface\|non_conformal::"` over `crates/*/tests`, 33 files at 2904cbfa7, among them the sliding files of `rcfd-api`, `rcfd-cli` and `rcfd-fv`), and `rcfd-mesh` `--lib` | every non-ignored test ok | rule 3; the lead's instruction | ok | 1 | unchanged default output |
| GR2 | the gate rule of the brief on the new run | every test of `mesh_interfaces_f1030` ok; failed tests a subset of the base run 49646095945's three | the brief (task 4) | met | 1 | unchanged default output |
| N2 | `git diff --stat 2904cbfa7 <head before the addendum>` names only this ADR, `non_conformal.rs` and a new patch file | none else | the lead's instruction (files owned) | none else | 1 | unchanged default output |

Locally, once each with `CARGO_BUILD_JOBS=2`: `cargo test -p rcfd-api --release --test mesh_interfaces_f1030 --
--test-threads=1 --nocapture`; `cargo test -p rcfd-mesh --release --lib`; `python scripts/fmt_check.py rcfd-mesh
rcfd-api`; `cargo clippy -p rcfd-mesh -p rcfd-api --all-targets -- -D warnings`. Then the registered run: one full gate
(`git push origin HEAD:refs/heads/gate/f1030-named-interface-pairs`, `gh workflow run gate.yml --ref
gate/f1030-named-interface-pairs -f os=windows-latest -f shards=4`), its logs read, the branch deleted. If B2 fails
outside the base's failures, the fix moved a recorded result: that is reported with the bits and the options, and no
test or table is edited (the lead's instruction).

**Mutations.** MU6 (committed as `crates/rcfd-mesh/src/non_conformal.mutation.patch`? no: beside the test it must fail,
`crates/rcfd-api/tests/mesh_interfaces_f1030_x1.mutation.patch`, first line `# expect-fail: cargo test --release -p
rcfd-api --target-dir target/mutation --test mesh_interfaces_f1030 x1_an_axis_other_than_z_on_the_turned_mesh`): the join
calls `clip_polygon_within(&sa, cb, 0.0)`; must fail X1. MU1 (the committed patch of the first part) is run again on the
fixed code: X1 must fail; with X1 passing unmutated, MU1 is then shown caught.

**Decision rule.** Done for F-1030 if X1, B1, B2, GR2 and N2 hold with no amendment of this registration and MU6 and MU1
are caught; every row of ADR 1111's first table that the gate runs is then observed again, unamended, in this run.
Partial otherwise.

## Addendum 2 (2026-12-16): Registration 2 stopped, the fix moves recorded bits

The fix F1 was committed at ae0271173 and the registered local steps ran once there. Results:
- X1, unchanged: **met**. Counts [7296, 16780, 13984, 4824] both; face centres 6.800e-16, area vectors 4.831e-15, cell
  centres 6.661e-16, volumes 2.912e-15 (limit 1e-12). The other nine tests of `mesh_interfaces_f1030` passed (B1).
- `python scripts/fmt_check.py rcfd-mesh rcfd-api` exit 0; `cargo clippy -p rcfd-mesh -p rcfd-api --all-targets -- -D
  warnings` exit 0.
- `cargo test -p rcfd-mesh --release --lib`: 76 passed, **1 failed**:
  `non_conformal::tests::g0_planar_join_bit_identical_to_head_80c26e9`, its second recorded hash (the planar join of
  `annulus_3d(48, 16, 2, 0.5, 1.0, 0.2, 0, Uniform)` to `annulus_3d(48, 11, 3, 0.5, 1.0, 0.2, 0.2, Uniform)` at z = 0.2):
  8222235571215756079 against the recorded 0x7c6b5d7b77039063 (Windows). Its first hash (the channel join) held.
- Measured to name the bits (once each): `case_hashes_w48u` 1 passed; `baseline_hashes` 3 passed (1 ignored as on
  main); `cylindrical_interface_w44b` `t4_annulus_interface_case_without_the_keys_is_bit_identical` **failed**: run hash
  1136824457758749432 against the recorded 0x6eca7279950f43c3 (Windows), on `annulus_3d_interface` (a planar join of two
  annuli of 24 cells around).

Both moved records are planar joins of two annuli with the same count around: their radial edges are collinear up to the
roundings of the generator's sine and cosine, so the recorded meshes hold round-off crossings of the same kind as X1's 49
points, and F1 removes them. By the lead's instruction this is a stop: no test, hash or table is edited, nothing is made
opt-in, the gate is not run, and the mutations MU6 and the re-run of MU1 are not run. The fix is reverted on the branch
(8ee2e2947), so the head's code is that of 2904cbfa7; F1 and its mutation patch stay in the history and the scratch folder.
X1 stays a miss of F-1030; the verdict stays **partial**.

## Open questions for the maintainer (Registration 2)

4. **The fix of X1 moves two recorded planar-join results.** Options: (a) approve re-recording the second hash of `g0`
   and T4's hash on Windows and on x86_64 Linux (edits of existing tests; the Linux values are not measurable on this
   machine) and land F1 as registered; (b) apply F1's tolerance on the cylindrical chart only (`join_non_conformal`
   keeps `clip_polygon`, the planar records hold), registered again under F-1030 with X1, B1, B2 and a full gate; the
   round-off crossings of planar joins remain a stated limit; (c) leave X1 a miss and narrow F-1030 to the +z axis.
   Recommended: (b), the smallest change that keeps every recorded bit seen here and makes X1 hold; whether sliding
   meshes move is then decided by the gate's B2.

## Registration 3 (2026-12-16): the X1 fix on the cylindrical chart only (rule 13)

**REGISTERED 2026-12-16, written before any code of this change and before any run of its checks**, at 60a79c01e. Same
rules (`docs/process/agent-rules.md`, version 6), same brief, model (Claude Opus 5.5) and scratch folder. Question 4 is
answered by option (b), taken on the maintainer's standing instruction of 2026-11-26 (take the recommendation), as the
lead relayed it; option (a) is an edit of existing tests and is not taken. Size (agent): done; 0; 0; 0; 20000.

**The cause** is the one measured in Registration 2 (49 round-off crossings of collinear edges in the Sutherland-Hodgman
test of `clip_polygon`).

**The change (F2).** F1 of Registration 2, restricted: the crate-private `clip_polygon_within(subject, clip, eps)` in
`non_conformal.rs`, with `clip_polygon(subject, clip)` as `clip_polygon_within(subject, clip, 0.0)` (bit for bit the old
function; its other caller `sliding_periodic.rs` is unchanged). `join_impl` passes `eps = d` (the join's merge distance)
when it joins on the cylindrical chart (`join_non_conformal_cylindrical`) and `eps = 0.0` on the plane
(`join_non_conformal`), so every planar join keeps its bits. No public signature changes; no other file of the library.

**Stated limit.** The round-off crossings of collinear edges remain in planar joins (they are in the recorded bits of
`g0_planar_join_bit_identical_to_head_80c26e9` and of `cylindrical_interface_w44b` T4); a planar join of a turned mesh is
not invariant under the turn to round-off. This is not checked and not claimed.

**Checks of Registration 3.**

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| X1 | `x1_an_axis_other_than_z_on_the_turned_mesh`, unchanged, as registered above | counts equal; each at most 1e-12 | the tolerance table, row "Same discrete problem by two routes" | 5e-15 (F1 measured 4.8e-15) | 2e2 | code verification |
| B1 | every other test of `mesh_interfaces_f1030`, unchanged | as registered above | ADR 1111's rows | met | 1 | code verification |
| P1 | `non_conformal::tests::g0_planar_join_bit_identical_to_head_80c26e9` and `cylindrical_interface_w44b` T4, records untouched | pass | rule 3; the lead's instruction | pass | 1 | unchanged default output |
| H1 | `case_hashes_w48u`, `baseline_hashes` | pass | rule 3 | pass | 1 | unchanged default output |
| B2 | in the gate: every existing test file that reaches the join, among them `cylindrical_interface_w44b`, `periodic_pairs_f1029` and the sliding files of `rcfd-api`, `rcfd-cli` and `rcfd-fv`, and `rcfd-mesh` `--lib` | every non-ignored test ok | rule 3 | ok | 1 | unchanged default output |
| GR3 | the gate rule of the brief on the new run | every test of `mesh_interfaces_f1030` ok; failed tests a subset of the base run 49646095945's | the brief (task 4) | met | 1 | unchanged default output |
| N3 | `git diff --stat 60a79c01e <head before the addendum>` names only this ADR, `non_conformal.rs` and the new patch file | none else | the lead's instruction (files owned) | none else | 1 | unchanged default output |

Locally, once each, with `CARGO_BUILD_JOBS=2`: `cargo test -p rcfd-api --release --test mesh_interfaces_f1030`;
`cargo test -p rcfd-mesh --release --lib`; `cargo test -p rcfd-api --release --test cylindrical_interface_w44b --test
case_hashes_w48u --test baseline_hashes`; `python scripts/fmt_check.py rcfd-mesh rcfd-api`; `cargo clippy -p rcfd-mesh -p
rcfd-api --all-targets -- -D warnings`. If P1 fails, stop and report: no record is edited. Then the registered run: one
full gate (`git push origin HEAD:refs/heads/gate/f1030-named-interface-pairs`, `gh workflow run gate.yml --ref
gate/f1030-named-interface-pairs -f os=windows-latest -f shards=4`), its logs read, the branch deleted.

**Mutations.** MU6, committed as `crates/rcfd-api/tests/mesh_interfaces_f1030_x1.mutation.patch` (first line
`# expect-fail: cargo test --release -p rcfd-api --target-dir target/mutation --test mesh_interfaces_f1030
x1_an_axis_other_than_z_on_the_turned_mesh`): the cylindrical join's `eps` is 0; must fail X1. MU1 (the committed patch
of the first part, axis forced to +z) is run again on the fixed code: X1 must fail; with X1 passing unmutated, MU1 is
then shown caught. Each runs once on a scratch copy.

**Decision rule.** Done for F-1030 if X1, B1, P1, H1, B2, GR3 and N3 hold with no amendment of this registration and
MU6 and MU1 are caught. Partial otherwise. The five additive schema golden rows stay the maintainer's step (Addendum 1)
and are not made here.

## Addendum 3 (2026-12-16): results of Registration 3

The change F2 is c4847df25 (`non_conformal.rs`: `clip_polygon_within` at lines 236 to 259, `clip_eps` at lines 523 and
524, the call at line 554); MU6 is committed at 01700e8c0. No public signature changed; `clip_polygon` and
`sliding_periodic.rs` are unchanged in effect. Each step ran once.

| Id | Measured | Limit | Met |
|---|---|---|---|
| X1 | `x1_an_axis_other_than_z_on_the_turned_mesh` ok, locally and in the gate | counts equal; each at most 1e-12 | met |
| B1 | the other nine tests of `mesh_interfaces_f1030` ok, locally and in the gate | as registered | met |
| P1 | `rcfd-mesh --lib` 77 passed, 0 failed (2 ignored), `g0_planar_join_bit_identical_to_head_80c26e9` among them; `cylindrical_interface_w44b` 5 passed (1 ignored), T4 among them; records untouched | pass | met |
| H1 | `baseline_hashes` 3 passed (1 ignored as on main); `case_hashes_w48u` 1 passed | pass | met |
| B2 | gate run 49839410429 at 01700e8c0: no test of a file that reaches the join failed; `rcfd-mesh --lib` ok | every non-ignored test ok | met |
| GR3 | gate run 49839410429: the ten tests of `mesh_interfaces_f1030` ok; failed tests `b_m_the_record_of_main`, `z3c_solid_files_accepted_and_no_violation`, `view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn` (the base's three) and `n3_negative_control_a_shared_plain_write_is_read_partially` (`crates/rcfd-project/tests/write_new_f998.rs`, shard 4), outside the base | subset of the base's, a test outside it this work's miss until shown otherwise | met by the brief's rule, see below |
| N3 | `git diff --stat 60a79c01e 01700e8c0`: this ADR, `non_conformal.rs`, `mesh_interfaces_f1030_x1.mutation.patch` | none else | met |

Locally: `python scripts/fmt_check.py rcfd-mesh rcfd-api` exit 0; `cargo clippy -p rcfd-mesh -p rcfd-api --all-targets --
-D warnings` exit 0. In the gate, fmt and clippy passed on every shard; only the step tests failed.

**The failed test outside the base.** `n3_negative_control_a_shared_plain_write_is_read_partially` is a negative control
of ADR 0834 that counts partial reads of a racing reader thread against a writer thread with 2 ms sleeps; it measured
`Counts { full: 114, partial: 0, sharing: 0, absent: 726, other: 0 }`, so the readers never met the write. `rcfd-project`
depends on `rcfd-core` alone (`cargo tree -p rcfd-project -e normal,dev,build`); this work changes `rcfd-mesh` and
`rcfd-api`, so the binary of that test is built from the same sources as in the base run, where it passed, and in the
first gate run 49809554737, where it passed. It is a timing failure of a shared runner, not this work's.

**Mutations.** On a scratch copy (git archive of 01700e8c0), once each: MU6 (the cylindrical join's `eps` 0): X1
**caught** (failed at the comparison assert, line 292). MU1 (the axis forced to +z): X1 **caught** (the turned case's
mesh build fails, line 85); MU1 is now shown caught, with X1 passing unmutated. MU2 to MU5 were caught in the first part.

**Size (actual):** done; 0; 0; 0; about 25000 bytes read.

**Decision by the registered rule: done** for F-1030's registered part: X1, B1, P1, H1, B2, GR3 and N3 hold with no
amendment of Registration 3, and MU6 and MU1 are caught. GR3 rests on the evidence above; if the lead reads GR3 as
the strict subset, it is partial for that one test. Stated limit: planar joins keep their round-off crossings. The
additive schema golden edit of the five `mesh.interfaces` keys (Addendum 1) stays the maintainer's step at the merge.

## For the lead: roadmap entries (Registration 3)

> Status of F-1030: done.

> Note: ADR 1111, 2026-12-16, done: mesh.interfaces splits a mesh file or recipe of two disconnected blocks by rotor_zone and joins them by the frozen cylindrical join with ADR 0112's 70-degree refusal; the generator's blocks give its mesh and frozen MRF run bit-equal, a turned interface gives the turned mesh within 1e-12 (the cylindrical join clips within its merge distance; planar joins keep their bits), gate run 49839410429.

The same entries are in `docs/roadmap/proposals/1111-F-1030.json`.

## Amendment 2 (2026-12-16): the additive inventory edit, and K2 restated for it

Written and committed before the edit and before any run of the restated check. The lead relays the maintainer's word of
2026-12-16, given to the lead's question "May I add the six additive rows to the case schema golden for the
`mesh.interfaces` keys (five) and `mesh.sliding.interface` (one), so F-1030 and F-1031 can merge?": **"yes, add the six
schema golden rows"**. Five of the six are this item's (`case:mesh.interfaces.*.` axis, origin, rotor_patch, rotor_zone,
stator_patch); the sixth is F-1031's and is not made here. This answers question 1 of Addendum 1. The lead also accepts
gate run 49839410429 (its `n3` race control is repaired on main by ADR 1113).

**The edit.** `apps/studio-web/capabilities/inventory.json` and `docs/studio-coverage.md` are regenerated with `npm run
capabilities` in `apps/studio-web`, from binaries of this branch's head (`cargo build --release -p rcfd-cli -p
rcfd-runner -p rcfd-mcp`, `CARGO_BUILD_JOBS=2`, the scratch target). Limit, fixed here: the diff of `inventory.json` is
exactly the five rows added and the counts that follow (`case_key` 961 to 966, total 1397 to 1402), with no row removed
or changed; the diff of `studio-coverage.md` holds only what follows from those. Anything else stops the edit and is
reported. Before it, `git fetch origin`: origin/main f60a6422d does not change `inventory.json`, `studio-coverage.md`,
`schema.rs` or `docs/case-schema.md` since the base 862fa34c4 (`git diff --stat` empty), so main is not merged in. The
golden files are committed alone, last.

**K2 restated.** K2 as registered measured the live schema against the committed inventory before the edit (live minus
committed = the five rows). The golden it measured against changes by this edit, so K2 cannot hold after it; it is
restated because of that, not because of a result. K2 was met in the registered runs (Addendum 1; gate runs 49809554737
and 49839410429). The old test `k2_the_inventory_gains_only_the_five_keys` stays in the file unchanged in its body as the
ignored record of that result (rule 2), with the reason in its `#[ignore]`. The restated check:

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| K2b | `k2b_the_inventory_holds_the_five_keys`: the same leaf walk of `case_schema().to_json_schema()` against the `case_key` rows of the committed `inventory.json` | live equals committed; the five rows present with types array, array, string, string, string | the acceptance (a5); rule 3; the maintainer's word above | as stated | 1 | unchanged default output |

Checks after the edit, once each, locally (no gate run: no solver or library source changes): K1 and K2b; `npx vitest run
tests/unit/capabilities.spec.ts` in `apps/studio-web`; `cargo test -p rcfd-api --release --test case_schema_page`;
`cargo test -p rcfd-cli --release --test docs_site`; `python scripts/fmt_check.py rcfd-api`; `python
scripts/roadmap_proposals.py check --start 1204 docs/roadmap/proposals/1111-F-1030.json`; `python
scripts/process_report.py --check`.

Under the registered decision rule ("no amendment"), this amendment is the lead's to read. It changes the golden that K2
measured against and no other check, so I read it as not deciding the outcome: the verdict stays done if every check
above holds.

## Addendum 4 (2026-12-16): results of Amendment 2

`git fetch origin`: origin/main f60a6422d changes none of `inventory.json`, `studio-coverage.md`, `schema.rs` and
`docs/case-schema.md` since 862fa34c4, so main was not merged. The binaries of fa6f6fbc5 were built in the scratch
target, and `npm run capabilities` wrote `{"service_method":69,"mcp_tool":82,"cli_command":55,"cli_option":224,
"case_key":966,"monitor_format_key":6,"total":1402}`. The golden files are committed alone at 80b965a6b. Each step ran
once.

The diff of `apps/studio-web/capabilities/inventory.json` (counts, then five added rows; nothing removed or changed):

```
-    "case_key": 961,
+    "case_key": 966,
-    "total": 1397
+    "total": 1402
+    {"id":"case:mesh.interfaces.*.axis","kind":"case_key","source":"settings.schema","type":"array"},
+    {"id":"case:mesh.interfaces.*.origin","kind":"case_key","source":"settings.schema","type":"array"},
+    {"id":"case:mesh.interfaces.*.rotor_patch","kind":"case_key","source":"settings.schema","type":"string"},
+    {"id":"case:mesh.interfaces.*.rotor_zone","kind":"case_key","source":"settings.schema","type":"string"},
+    {"id":"case:mesh.interfaces.*.stator_patch","kind":"case_key","source":"settings.schema","type":"string"},
```

The diff of `docs/studio-coverage.md` (only what follows from those):

```
-| Case schema keys | 961 |
+| Case schema keys | 966 |
-| **All** | **1397** |
+| **All** | **1402** |
-## Case schema keys (961)
+## Case schema keys (966)
-By section: ... `mesh` (115), ...
+By section: ... `mesh` (120), ...
```

| Check | Measured | Met |
|---|---|---|
| The inventory limit of Amendment 2 | exactly the five rows and the counts 961 to 966, 1397 to 1402; the report: the four lines above | met |
| K2b | live 966 rows, committed 966; live equals committed; the five rows present with their types | met |
| K1 | 6 of 6 rows (`mesh.required` 37 names) | met |
| `tests/unit/capabilities.spec.ts` (`npx playwright test --project=unit`, the binaries of fa6f6fbc5) | 8 passed | met |
| `case_schema_page` | 2 passed | met |
| `docs_site` | 2 passed | met |
| `python scripts/fmt_check.py rcfd-api` | exit 0 | met |

K2 is ignored as the record of its met runs (Amendment 2). No gate run: no solver or library source changed. One
command error, not a run of a check: my first call passed two test filters to cargo before `--`, so it ran no test. The
call that ran K1 and K2b is the one above. A first try of the spec with vitest found no file, because the spec runs under
Playwright's `unit` project.

**Decision.** Done, read as Amendment 2 states (the golden edit does not decide the outcome); the lead reads it under
the "no amendment" clause. Question 1 is answered and carried out. The proposal file is unchanged (done).
