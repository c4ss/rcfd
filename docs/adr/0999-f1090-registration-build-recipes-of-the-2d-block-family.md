# ADR 0999: F-1090 registration: build recipes of the 2-D block family (box_2d, channel_2d, channel_2d_interface, wedge_2d, nozzle_2d) in build_mesh

Status: **REGISTERED 2026-12-05, written before any code of F-1090 and before any run of its checks.** Before this text
nothing of F-1090 was written in the repository and nothing was compiled or run: the files under "What was read" were
read, and `df -h /e` gave 486 GB free on E:. Results go in the addenda at the end; nothing above them is changed after a
run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1090-build-recipes-2d-blocks.md` ([the brief](briefs/f1090-build-recipes-2d-blocks.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1090-build-recipes-2d-blocks`,
at the brief's commit aa4afb99 (the base B of every check below). Scratch folder
`E:/projects/cfd/w49i-work/f1090-build-recipes-2d-blocks-scratch`, with `CARGO_TARGET_DIR` its `target` and
`CARGO_BUILD_JOBS=8`. Roadmap item F-1090 (deps F-1088), scoped by
[ADR 0942](0942-retiring-the-mesh-generator-enumeration-build-tools-feature-toggles-and-region-roles-plan.md) (key
`build-recipes-2d-blocks`, its A2 to A4 and the equivalence checks E1 to E3). It adds families to the tool of
[ADR 0988](0988-f1088-registration-build-mesh-tool-and-the-cavity-2d-family.md), whose checks were run unamended by
[ADR 0994](0994-f1088-registration-adr-0988-checks-run-again-unamended.md) and closed by
[ADR 0996](0996-f1088-registration-n1-against-fixed-commits.md).

Size (agent): done; 0; 0; 1; 330000

## The item

The acceptance of F-1090, read from `docs/roadmap.json` by a script (equal to the brief's text):

> Every limit not stated here is registered in the ADR before the run. build_mesh takes the families box_2d, channel_2d, wedge_2d, nozzle_2d and channel_2d_interface with every option the generator takes today as a build parameter (grading, wall_layers with first_layer_height, target_y_plus, layer_growth, layer_walls and the layer reference values, periodic_x and periodic_y, ramp, throat and exit heights, the _right counts) and refuses with today's message text an option check_mesh_options (crates/rcfd-api/src/sim.rs:425-489) refuses. Equivalence E1 to E3 of ADR 0942, for each generator of the family and each case of the inventory that uses it (the case files case_hashes_w48u.rs reads, the inline cases of baseline_hashes.rs, read and not edited, and cases of the registration that cover every option of the family): E1, the mesh written by the build tool and read back from its file equals the generator's mesh in memory (content_hash, the bits of every coordinate, every patch's kind, start, size, periodic partner and rotation, every zone); E2, its derived geometry (face centres, area vectors, cell centres, volumes) is equal bit for bit; E3, the case run with mesh.file naming the built file gives the field and face-flux bits of the generator path after the registered iterations, hashed as baseline_hashes.rs hashes them. A difference is a known miss with a diagnosis, never a tolerance, and the family stays disabled in the translator until E1 to E3 pass. Defaults keep their bits: a case, mesh or call that does not use the new capability gives the bytes it gave before, and baseline_hashes.rs and the case and mesh hash tables pass unedited.

Clauses: **b1** `build_mesh` takes the families `box_2d`, `channel_2d`, `wedge_2d`, `nozzle_2d` and `channel_2d_interface`;
**b2** with every option the generator reads today as a build parameter; **b3** an option `check_mesh_options` refuses is
refused with today's message text; **b4** E1 on every case of the inventory of each generator and on the registered cases;
**b5** E2 likewise; **b6** E3 likewise, after 60 iterations, hashed as `baseline_hashes.rs` hashes; **b7** a difference is a
known miss with a diagnosis, never a tolerance (the translator of F-1102 is not touched here, so no family is enabled in
it); **b8** defaults keep their bits: `baseline_hashes.rs` and the case and mesh hash tables pass unedited, and a call of
`cavity_2d` writes the bytes it wrote before.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, before any other work; the roadmap entry of F-1090 and the titles
of F-1090 to F-1099 (by a script); ADR 0942 in full; ADR 0994 and ADR 0996 in full; ADR 0988 lines 1 to 120 and 225 to 300
(the item, what it read, D1 to D5, the golden-edit commit, the mutations, the decision rule, its open question 1 and its
addendum 1, which stopped after the registration for the same kind of reason as below). Code, at aa4afb99:

- `crates/rcfd-workspace/src/build.rs` in full (449 lines: `Family`, `FAMILIES`, `today_says`, `build_family`,
  `native_bytes`, `recorded`, `Workspace::build_mesh`, `verify_built`).
- `crates/rcfd-mcp/tests/build_mesh_f1088.rs` in full (1087 lines), in particular C6 at lines 334 to 432, whose case (a)
  at lines 346 to 351 is `json!({"family": "box_2d", "name": "a"})`, expected refused at `/family` with error 1003;
  `crates/rcfd-mcp/tests/build_mesh_f1088.mutation.patch` in full (a diff of `build.rs` whose context is lines 106 to 117
  of `build_family`); `crates/rcfd-mcp/src/project.rs` lines 318 to 340 (the `build_mesh` descriptor) and the
  `build_mesh` entry of `crates/rcfd-mcp/tests/golden/tools_list_project_f270.json` (three strings name the families: the
  description's "Families: cavity_2d (params nx, ny, lx, ly).", `family`'s "the build family: cavity_2d" and `params`'s
  "the family's parameters (cavity_2d: nx, ny, lx, ly); any left out takes its default"); the list of test files that read
  that golden (by `grep`: `build_mesh_f1088`, `default_f1`, `design_uq_sobol_f339`, `doc_counts_f1021`,
  `golden_every_tool_f1001`, `import_mesh_units_f1024`, `inspect_mesh_f1023`, `inspect_mesh_list_f1023`,
  `project_list_f270`, `solid_tools_f405`, `tool_list_f275`); `docs/mcp-tools.md` line 267 (the `build_mesh` row).
- `crates/rcfd-api/src/sim.rs` lines 300 to 500 (`wall_layer_grading`, which reads `mesh.wall_layers`,
  `first_layer_height`, `target_y_plus`, `layer_u_tau`, `layer_reference_velocity`, `layer_reference_length`,
  `layer_walls`, `layer_growth`, `ny`, `ly` and `physics.nu`; `check_mesh_options` in full) and lines 640 to 960
  (`build_mesh`, `build_untransformed_mesh`: the file branch, and the generator branches of `box_2d`, `channel_2d`,
  `channel_2d_interface`, `wedge_2d` and `nozzle_2d` with every key each reads).
- `crates/rcfd-api/src/schema.rs` lines 60 to 312 (the mesh keys with their defaults and ranges; `physics.nu`, float 0.01,
  at least 0); `crates/rcfd-api/src/comp.rs` lines 100 to 135, `crates/rcfd-api/src/init.rs` lines 60 to 110 and the
  `grep` of `crates/rcfd-api/src` for readers of the family keys outside the builder (the compressible, variable-density
  and VOF refusals of `periodic_x`/`periodic_y`, `adapt.rs`, `refine.rs`, `mesh_preview.rs`, `feature_catalogue.rs`: none
  changes the numbers of a run that starts).
- `crates/rcfd-mesh/src/gen.rs` lines 81 to 124 (`axis_coords`) and the patch names of `box_2d_graded` and `channel`
  (`xmin`, `xmax`, `ymin`, `ymax`, `frontAndBack`; `inlet`, `outlet`, `walls`, `sides`); `crates/rcfd-mesh/src/layers.rs`
  lines 1 to 112 (`flat_plate_cf`, `flat_plate_u_tau`, `first_cell_height_from_y_plus`, `wall_segment_sizes`,
  `wall_layer_axis_sizes`).
- `crates/rcfd-api/tests/baseline_hashes.rs` in full (the inline cavity and heated-cavity cases, the hash, the registered
  values); `crates/rcfd-api/tests/case_hashes_w48u.rs` lines 1 to 135 (`case_files`, `doc_blocks`); the case files of the
  inventory below; `crates/rcfd-io/src/native_mesh.rs` (`mesh_differences` at line 756).
- `docs/process/tolerances.md` line 15 (row "Bit-identity of default output"); `scripts/process_report.py` sections c and r.

No published source is needed: the item moves existing generators' output into a file and back and compares bits; no
algorithm is new. The layer heights of the registered cases below are checked by the closed forms the code cites
(`layers.rs` lines 4 to 29: h1 = 2 y+ nu / u_tau, u_tau = U sqrt(Cf / 2), Cf = 0.455 / ln^2(0.06 Re_x)), only to make sure
each registered stack is one the generator accepts. No vendor document is used.

### Arithmetic beforehand (read in the files, not run)

The inventory of the five generators (the files `case_hashes_w48u.rs` walks: `cases/`, `example-projects/quick-start`
and `wind-tunnel` `cases/` and `meshes/`, every crate's `tests/fixtures/`, the `toml` blocks of `docs/**/*.md`; and the
inline cases of `baseline_hashes.rs`), by `grep` of `generator = "<name>"`:

- `box_2d`: the three inline heated cases of `baseline_hashes.rs` (24 x 24, `grading = 4.0`, with the algorithms simple,
  simplec and piso); `cases/channel/kepsilon_channel.toml` (4 x 14, `periodic_x`), `cases/channel/sst_channel.toml` (4 x
  60, `periodic_x`, 16 wall layers from `target_y_plus = 1` with `layer_u_tau = 1`, `layer_growth = 1.1`,
  `layer_walls = "both"`, `physics.nu = 1/395`), `cases/rotating_channel/rotating_channel.toml` (4 x 40, `periodic_x`),
  `cases/sod/sod.toml` (100 x 1); `example-projects/quick-start/cases/heated-cavity-ra1e3.toml` and `-ra1e4.toml` (40 x
  40); `example-projects/wind-tunnel/cases/step-re400.toml` and `step-re800.toml` (200 x 40, 8000 cells).
- `channel_2d`: `cases/channel/kepsilon_inlet.toml` (24 x 12), `cases/channel/profile_inlet.toml` (24 x 20),
  `cases/packed_bed/packed_bed.toml` (40 x 8); the block of ADR 0209 (40 x 10).
- `wedge_2d`: `cases/wedge/wedge.toml` (60 x 20, ramp at 0.2, 10 degrees); the block of `docs/tutorials/mcp-design-loop.md`
  (40 x 12, ramp at 0.5, 6 degrees).
- `nozzle_2d` and `channel_2d_interface`: no case of the inventory. Their options are covered by registered cases only.

Estimate: 17 inventory cases (a docs block that does not parse as a case is not in it, as in F-1088). The registered values
of `baseline_hashes.rs` that fall on these generators (its lines 123 to 167; `rotating_channel` is its ignored known
difference and is not one): heated-simple (60, 30a23d946786fd8a), heated-simplec (60, 7d35b1f2f7fcc4b7), heated-piso (40,
fe7b5aa0a252ec0f), packed_bed (60, 19e53df373637262), sod (60, e1612365139bf898), wedge (60, e198a93b898bd79b),
kepsilon_channel (60, 6ddc55969af2a835): 7 values, registered for every platform.

The layer stacks of the registered cases (below), each checked against `wall_segment_sizes`' two refusals (layers < cells
of the segment; layer thickness < segment length): R1 lower wall, 4 layers from 0.01 growing 1.3 in 10 cells over 1.0:
0.0619 thick. R2 `nu = 1e-3`, U = 1, x = 1: Re_x = 1000, ln(60) = 4.094, Cf = 0.455 / 16.76 = 0.0272, u_tau = 0.1165,
h1 = 2 x 1 x 1e-3 / 0.1165 = 0.0172; both walls, 5 cells per half over 0.5, 3 layers growing 1.2: 0.0625 thick. R5 both
walls, 5 cells per half over 0.25, 3 layers from 0.005 growing 1.25: 0.0191 thick. R6 `nu = 1e-4`, U = 1, x = 2: Re_x =
2e4, ln(1200) = 7.09, Cf = 0.00905, u_tau = 0.0673, h1 = 2 x 2 x 1e-4 / 0.0673 = 0.00595; lower wall, 8 cells over 0.5,
2 layers growing 1.2: 0.0131 thick. Every stack is accepted.

### The conflict with an existing test (found before any code)

`build_mesh_f1088.rs` C6 (a) calls `build_mesh` with `{"family": "box_2d", "name": "a"}` and requires error 1003 at
`/family` (lines 346 to 351, assertion at line 431). Once `box_2d` is a family, as b1 requires, that call builds a mesh and
C6 fails. No design of F-1090 keeps both: the acceptance names `box_2d` as a family. Rule 2 does not allow an edit of an
existing test, and the lead's note to the brief says to stop after the registration in that case. The work therefore stops
after this registration (open question 1); on the maintainer's answer it resumes under this registration with no
amendment, or with an amendment written before any code if the answer is other than (a) or (b).

## Design

Nothing that does not name one of the new families takes a new line of code on its path. No file of `rcfd-api`,
`rcfd-io`, `rcfd-mesh` or `rcfd-runner` is edited; every generator is reached through the public
`rcfd_api::sim::build_mesh` of a case naming it, as F-1088's D2.

- **D1, the family table** (`crates/rcfd-workspace/src/build.rs`). `FAMILIES` gains five entries after `cavity_2d`, in
  this order, each with its parameters (sorted) and the generator it drives (its own name); the `Family` struct gains the
  list of its count parameters (`counts`). The parameters are every key the generator's branch of
  `build_untransformed_mesh` and `wall_layer_grading` read:
  - `box_2d`: `first_layer_height`, `grading`, `layer_growth`, `layer_reference_length`, `layer_reference_velocity`,
    `layer_u_tau`, `layer_walls`, `lx`, `ly`, `nu`, `nx`, `ny`, `periodic_x`, `periodic_y`, `target_y_plus`,
    `wall_layers` (16); counts `nx`, `ny`.
  - `channel_2d`: `depth`, `first_layer_height`, `grading`, `layer_growth`, `layer_reference_length`,
    `layer_reference_velocity`, `layer_u_tau`, `layer_walls`, `lx`, `ly`, `nu`, `nx`, `ny`, `target_y_plus`,
    `wall_layers` (15); counts `nx`, `ny`.
  - `channel_2d_interface`: `depth`, `grading`, `lx`, `ly`, `nx`, `nx_right`, `ny`, `ny_right` (8); counts `nx`, `ny`,
    `nx_right`, `ny_right`.
  - `wedge_2d`: `lx`, `ly`, `nx`, `ny`, `ramp_angle`, `ramp_start` (6); counts `nx`, `ny`.
  - `nozzle_2d`: `exit_height`, `lx`, `ly`, `nx`, `ny`, `throat_height` (6); counts `nx`, `ny`.
  - `cavity_2d` unchanged: `lx`, `ly`, `nx`, `ny`; counts `nx`, `ny`.
- **D2, the parameter `nu`.** `wall_layer_grading` turns `target_y_plus` into a first height with `physics.nu`, a key
  outside `mesh`; `sst_channel.toml` uses it with `nu = 1/395`, so the build cannot leave it at the schema's 0.01. The
  parameter `nu` of `box_2d` and `channel_2d` is the case key `physics.nu`; every other parameter `p` is `mesh.<p>`. The
  build's case value is `{"mesh": {...}}` as today, plus `{"physics": {"nu": v}}` only when the call gives `nu`, so a
  `cavity_2d` call builds the same case value as before. Taken on the maintainer's standing instruction of 2026-11-11 (take
  the recommendation): it is the option the generator reads, named for its key; the alternative, a family that cannot
  reproduce `sst_channel.toml`, fails b2 and b4.
- **D3, the build** (b1, b2). `build_family` as today: unknown keys refused first (D5), then `Case::from_json` and
  `rcfd_api::sim::build_mesh`; each parameter materialised as `{"value": case.get(path), "default": not given}`;
  `recipe_counts` the family's count parameters with an integer value. The lines 106 to 117 of `build_family` that the
  committed patch of F-1088 names as its context are kept as they are, so that patch still applies (N1f (iii)).
- **D4, located diagnostics.** A diagnostic at `mesh.<p>` or at `physics.nu` maps to `/params/<p>` (`/params/nu`) when `p`
  is a parameter of the family; any other path to `/params`, as today.
- **D5, refusals** (b3). Unchanged in form: a key that is not a parameter of the family is refused at `/params/<key>` with
  the valid names and today's generator text at `mesh.<key>` (`today_says`, unchanged), which is where every refusal of
  `check_mesh_options` lands for these families (each refused key is not one of the family's parameters: `wall_layers`
  of `channel_2d_interface`, `wedge_2d` and `nozzle_2d`; `grading` of `wedge_2d` and `nozzle_2d`; `periodic_x` and
  `periodic_y` of every family but `box_2d`; `periodic_z`, `core_fraction`, `r_interface`, `isotropic_interface`,
  `sector_angle` of all). A value the generator refuses keeps the generator's own text at D4's pointer.
- **D6, verify.** `verify_built` takes the recorded counts by the family's `counts`, not by the names `nx` and `ny`.
- **D7, the reply.** `provided.recipe_counts` lists the family's count parameters (for `cavity_2d` `nx` and `ny`, as
  today).
- **D8, the tool description** (`crates/rcfd-mcp/src/project.rs`, the `build_mesh` descriptor) and the `build_mesh` row
  of `docs/mcp-tools.md`. In each of the three strings named under "What was read", text is inserted and nothing removed
  or changed: the new families with their parameters after `cavity_2d`'s. The golden
  `tools_list_project_f270.json` therefore differs from the live list in those three strings by insertions only: the
  additive golden edit of rule 3 that the lead's note to the brief names, re-recorded by the lead and waiting for the
  maintainer's word at the merge. This work does not edit the golden (it is not among the brief's files); G1 runs the
  golden's tests on a scratch copy with the golden re-recorded by the registered script.

## The registered cases

Each is a complete case text, a mesh table M with a body, written in the test file. They cover every option of the
family that the inventory does not (`periodic_y`, `first_layer_height`, `layer_walls = "lower"`, the layer reference
values, `nu` with the reference values, `grading` and the layers on `channel_2d`, both `channel_2d_interface` forms, the
`wedge_2d` and `nozzle_2d` defaults and the throat and exit heights).

| Id | Generator | M (keys under `[mesh]` besides `generator`) | Body |
|---|---|---|---|
| R1 | box_2d | nx 8, ny 10, lx 2.0, ly 1.0, grading 2.0, wall_layers 4, first_layer_height 0.01, layer_growth 1.3, layer_walls "lower" | A, nu 0.01 |
| R2 | box_2d | nx 6, ny 10, lx 1.0, ly 1.0, wall_layers 3, target_y_plus 1.0, layer_reference_velocity 1.0, layer_reference_length 1.0, layer_growth 1.2 | A, nu 0.001 |
| R3 | box_2d | nx 6, ny 4, lx 1.0, ly 0.5, periodic_y true | P |
| R4 | channel_2d | nx 12, ny 8, lx 2.0, ly 0.5, depth 0.2, grading 3.0 | C, nu 0.01 |
| R5 | channel_2d | nx 12, ny 10, lx 2.0, ly 0.5, wall_layers 3, first_layer_height 0.005, layer_growth 1.25 | C, nu 0.001 |
| R6 | channel_2d | nx 12, ny 8, lx 2.0, ly 0.5, wall_layers 2, target_y_plus 2.0, layer_reference_velocity 1.0, layer_reference_length 2.0, layer_walls "lower" | C, nu 0.0001 |
| R7 | channel_2d_interface | nx 6, ny 4, nx_right 8, ny_right 6, lx 2.0, ly 0.5, depth 0.1, grading 2.0 | C, nu 0.01 |
| R8 | channel_2d_interface | nx 6, ny 4 | C, nu 0.01 |
| R9 | wedge_2d | nx 30, ny 10 | S |
| R10 | wedge_2d | nx 30, ny 10, lx 1.0, ly 0.5, ramp_start 0.0, ramp_angle 25.0 | S |
| R11 | nozzle_2d | nx 30, ny 8, lx 1.0, ly 0.2, throat_height 0.1, exit_height 0.15 | N |
| R12 | nozzle_2d | nx 30, ny 8 | N |

The bodies (TOML; shown here outside a `toml` fence so that the case hash table of `case_hashes_w48u.rs`, which reads
the `toml` blocks of `docs/`, does not gain a row):

```text
A:  [physics] nu = <nu>
    [boundaries.ymax] velocity = "fixed", velocity_value = [1.0, 0.0, 0.0]
    [boundaries.xmin], [boundaries.xmax], [boundaries.ymin]: velocity = "fixed"
    [solver] algorithm = "simple", convection = "linear_upwind", max_iterations = 60
P:  [physics] nu = 0.01, body_force = [0.0, 1.0, 0.0]
    [boundaries.xmin], [boundaries.xmax]: velocity = "fixed"
    [solver] algorithm = "simplec", convection = "upwind", max_iterations = 60
C:  [physics] nu = <nu>
    [boundaries.inlet] velocity = "fixed", velocity_value = [1.0, 0.0, 0.0]
    [boundaries.outlet] velocity = "zero_gradient", pressure = "fixed"
    [boundaries.walls] velocity = "fixed"
    [solver] algorithm = "simplec", convection = "upwind", max_iterations = 60
S:  the tables [solver], [compressible], [compressible.initial.left] and [boundaries.*] of cases/wedge/wedge.toml, as
    written there (xmin fixed at Mach 2, xmax and ymax extrapolate, ymin slip)
N:  S with [boundaries.ymax] compressible_bc = "slip" (the nozzle wall) in place of "extrapolate"
```

## Checks

Each check runs once, in the release profile, on the code commit (C, below), in
`crates/rcfd-mcp/tests/build_mesh_2d_blocks_f1090.rs` (T below; header `ADR 0999`, `F-1090`), unless the row says
otherwise. Each test of T prints a row per case with `met` or `MISSED` and ends in one assertion. "The legacy mesh" of a
case is `rcfd_api::sim::build_mesh` of the case as written, built in T independently of `rcfd_workspace::build`. The
definitions of E1 to E3 are ADR 0994's C7c, C8 and C9b, carried to the five generators:

- **K**, a case of the inventory: `mesh.source = "generator"` and `mesh.generator` one of the five, `nx ny <= 400000`;
  plus R1 to R12. **The build call of K**: family its generator, every parameter of the family with K's value (`get` of
  its path), name `k<i>`. **G0**: the legacy mesh of K with its `[mesh.transform]` removed. **K_file**: K with
  `mesh.source = "file"`, `mesh.file` the absolute path of the built file, and `generator` and every family parameter under
  `mesh` removed (every other key kept, `physics.nu` and the transform included). Out of scope (F-1095, F-1099): a K_file
  refused at its read with one of the two messages of F-1088's `out_of_scope` (adaptation or the coarse pre-solve on a mesh
  file).
- **E1** (file part) `mesh_differences(M, G0)` empty, M the built file read back by `native_mesh::read_file`; (case part)
  for every K_file read, the content hash of `build_mesh(K_file)` equals that of `build_mesh(K)`.
- **E2** face centres, face area vectors, cell centres and cell volumes of M and G0 as `f64` bits, by T's own loop.
- **E3** `Simulation::run(60)` of K and of K_file give equal (iterations, hash), the hash FNV-1a over the little-endian
  bytes of `to_bits` of `ux`, `uy`, `p`, `T` and the face fluxes, as `baseline_hashes.rs`. A K whose generator case does
  not start is listed and not in the E3 set, as in F-1088 (an R case among them is a miss of b6's coverage). The 7
  registered values above are compared with the K_file runs of their cases. E3 runs in two tests: `e3_...` on every K of
  at most 2000 cells, and `e3_heavy_..._record` (`#[ignore]`, a heavy record, run once with `--ignored`) on the K above
  2000 cells (the two `step-re*` cases), so the fast test covers the same code path.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| P1 | b1, b2 | `p1_each_family_materialises_its_defaults`: each of the five families called with `params` {} gives a result; its recipe holds exactly D1's parameters, each `default` true with the value of `get` of its path in the legacy case naming that generator alone; `recipe_counts` and the reply's `provided.recipe_counts` are D1's counts with those values; the file's mesh has the legacy mesh's content hash | 5 of 5 as stated | the acceptance (b1, b2); ADR 0942 A2; ADR 0988 D2 | 5 of 5 | 1 | code verification |
| P2 | b1, b2 | `p2_the_families_and_their_parameters`: (i) family `nope` refused 1003 at `/family`, the message listing `cavity_2d, box_2d, channel_2d, channel_2d_interface, wedge_2d, nozzle_2d`; (ii) each of the six with parameter `zz` refused at `/params/zz`, the message's valid list equal to D1's; (iii) family `box_3d` refused at `/family` saying it is not yet a build family; nothing written in any | 8 of 8 as stated, 0 bytes changed | the acceptance (b1, b2); ADR 0988 D5 | 8 of 8 | 1 | code verification |
| P3 | b3 | `p3_refusals_keep_todays_text`: (a) every refusal of `check_mesh_options` that applies to a new family, 38 calls: `periodic_z` true, `core_fraction` 0.3, `r_interface` 0.5, `isotropic_interface` true, `sector_angle` 30.0 on each of the five; `periodic_x` true and `periodic_y` true on the four but `box_2d`; `wall_layers` 3 on `channel_2d_interface`, `wedge_2d`, `nozzle_2d`; `grading` 2.0 on `wedge_2d`, `nozzle_2d`: 1003 at `/params/<key>`, the message holding the family's valid names and the text the legacy case with that key gives at `mesh.<key>` (non-empty); (b) 7 values the generator refuses, the message equal to the legacy case's first message: `box_2d` `wall_layers` 3 at `/params/wall_layers`; `box_2d` `wall_layers` 3, `target_y_plus` 1.0, `layer_u_tau` 1.0, `nu` 0.0 at `/params/nu`; `box_2d` `wall_layers` 3, `target_y_plus` 1.0 at `/params/target_y_plus`; `channel_2d` `ny` 7, `wall_layers` 2, `first_layer_height` 0.01 at `/params/wall_layers`; `wedge_2d` `ramp_angle` 70.0; `nozzle_2d` `throat_height` 0.0; `channel_2d_interface` `nx_right` -1, each at `/params/<key>`; nothing written in any | 45 of 45 as stated, 0 bytes changed | the acceptance (b3); `check_mesh_options` (`sim.rs` 425 to 489); ADR 0988 D5 | 45 of 45 | 1 | code verification |
| V1 | b1 | `v1_verify_rebuilds_each_family`: after the builds of R1 to R12, `verify` on each gives `equal` true with nothing written; after R7's recipe `nx_right.value` set to 9, `equal` false | 12 of 12 equal, writes 0, R7 changed false | ADR 0942 A2 (`verify`); ADR 0988 D8 | as stated | 1 | code verification |
| E1 | b4 | `e1_built_file_equals_the_generator_mesh`: E1 on every K (17 of the inventory and R1 to R12), the 7 cases of the registered values among them | 0 differences in every K, 0 refusals other than out of scope | the acceptance (b4, E1 of ADR 0942); the tolerance table, row "Bit-identity of default output"; ADR 0994 C7c | 0; 29 cases | 1 | unchanged default output |
| E2 | b5 | `e2_derived_geometry_bit_for_bit` on every K | 0 differing values in every K | the acceptance (b5, E2 of ADR 0942); the tolerance table, row "Bit-identity of default output"; ADR 0994 C8 | 0; 29 cases | 1 | unchanged default output |
| E3 | b6 | `e3_runs_on_the_built_file_give_the_generator_bits` on every K of at most 2000 cells; R1 to R12 each in the E3 set | every pair equal, 0 refusals other than out of scope, 12 of 12 R cases started; 7 of 7 registered values | the acceptance (b6, E3 of ADR 0942); `baseline_hashes.rs` lines 123 to 167; ADR 0994 C9b | 0 differ; about 25 pairs | 1 | unchanged default output |
| E3h | b6 | `e3_heavy_runs_on_the_built_file_give_the_generator_bits_record` (ignored, run once with `--ignored`) on the K above 2000 cells | every pair equal, 0 other refusals | as E3 | 0 differ; 2 pairs | 1 | unchanged default output |
| DC | b8 | `dc_cavity_2d_writes_the_bytes_it_wrote`: the call P of F-1088 (`cavity_2d`, `nx` 8, `ny` 5, `lx` 2.0): the `.rcfdmesh` bytes equal `native_mesh::to_bytes` of the `NativeMesh` T builds from the legacy mesh, counts {nx 8, ny 5} and the recipe T writes out (ADR 0994 C2's values); the recipe file equals that recipe pretty-printed with a final newline | equal bytes, both files | rule 3; the tolerance table, row "Bit-identity of default output"; ADR 0994 C2 | equal | 1 | unchanged default output |
| G0 | b8 | `g0_the_build_mesh_entry_differs_from_the_golden_by_insertions_only`: the live project list's `build_mesh` entry equals the golden's but for its three family strings; each live string is the golden's with one inserted segment (common prefix and suffix cover the golden string); every other tool is not read here | as stated | rule 3 (the class of additive golden edits); the lead's note to the brief | as stated | 1 | unchanged default output |
| G1 | b8 | on a `git archive` copy of C in the scratch folder whose golden has its `build_mesh` entry replaced by the live one (script `regolden.py` in the scratch folder: the three strings, nothing else): `project_list_f270`, `tool_list_f275`, `project_w48f`, `project_runs_w48f`, `golden_every_tool_f1001`, `doc_counts_f1021`, `inspect_mesh_list_f1023`, `import_mesh_units_f1024`, `solid_tools_f405`, `default_f1` | 0 failed | rule 3; ADR 0988 G1 | 0 failed | 1 | unchanged default output |
| DE | b8 | `--lib` of `rcfd-workspace` and `rcfd-mcp`; `rcfd-mcp` `build_mesh_f1088` (with C6 as the maintainer's answer to question 1 leaves it), `build_mesh_same_transform_f1088`, `define_region_f1027`, `inspect_mesh_f1023`, `mesh_setup_f272`; `rcfd-api` `native_mesh_f1087`, `case_hashes_w48u`, `w48v_case_hashes` | 0 failed | rule 3; the acceptance (b8); ADR 0994 DE | 0 failed | 1 | unchanged default output |
| B1 | b8 | `baseline_hashes`, the file unedited | pass | rule 3; the acceptance (b8) | pass | 1 | unchanged default output |
| N1f | b8 | (i) `git diff --stat aa4afb99 H`, H the head after the results commit, names exactly this ADR, `build.rs`, `project.rs`, `docs/mcp-tools.md`, T, `build_mesh_2d_blocks_f1090.mutation.patch`, `docs/roadmap/proposals/0999-F-1090.json` and, only as question 1's answer allows, `build_mesh_f1088.rs`; (ii) `git apply --check` at H of F-1088's committed patch without its first line passes | (i) these files and none else; (ii) applies | rule 2; rule 3; rule 9; ADR 0996 N1f | as stated | 1 | unchanged default output |

**The registered run**, each command once, in the worktree, with
`CARGO_TARGET_DIR=E:\projects\cfd\w49i-work\f1090-build-recipes-2d-blocks-scratch\target` and `CARGO_BUILD_JOBS=8`, on
the code commit C (the library change, D8, T and the mutation patch in one commit after the registration and, if question
1 is answered (a) or (b), the edit of `build_mesh_f1088.rs` it names in its own commit before C):

0. by rule 7: `cargo fmt -p rcfd-workspace -p rcfd-mcp --check`; `cargo clippy -p rcfd-workspace -p rcfd-mcp
   --all-targets -- -D warnings`; `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp` (the binaries some named
   tests start);
1. `cargo test -p rcfd-mcp --release --test build_mesh_2d_blocks_f1090 -- --test-threads=1 --nocapture` (P1 to P3, V1,
   E1, E2, E3, DC, G0), then `cargo test -p rcfd-mcp --release --test build_mesh_2d_blocks_f1090
   e3_heavy_runs_on_the_built_file_give_the_generator_bits_record -- --ignored --nocapture` (E3h);
2. `cargo test --release --no-fail-fast --lib -p rcfd-workspace -p rcfd-mcp`; `cargo test -p rcfd-mcp --release
   --no-fail-fast --test build_mesh_f1088 --test build_mesh_same_transform_f1088 --test define_region_f1027 --test
   inspect_mesh_f1023 --test mesh_setup_f272`; `cargo test -p rcfd-api --release --no-fail-fast --test native_mesh_f1087
   --test case_hashes_w48u --test w48v_case_hashes` (DE);
3. `cargo test -p rcfd-api --release --test baseline_hashes` (B1);
4. G1 on the scratch copy, `cargo test -p rcfd-mcp --release --no-fail-fast` with the ten test files named, the same target
   folder;
5. after the results commit: N1f; `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py
   check --start 1144 docs/roadmap/proposals/0999-F-1090.json`; `python scripts/process_report.py --check`.

A command of more than two minutes runs in the background and is waited for. A test that fails on a file refused by the
operating system under the shared machine's load is reported as such, not run again.

**Defaults (rule 3).** A `cavity_2d` call builds the same case value, materialises the same parameters and counts and
writes the same bytes (DC; F-1088's C1 to C6 in DE); no file of the solver is touched; `baseline_hashes.rs`, the case
hash tables and every existing test are unedited (B1, DE, N1f), except `build_mesh_f1088.rs` C6 (a) as question 1's
answer allows. The one golden the work changes is named in D8 and G0 (additive, not edited here).

## Negative controls and mutations (rule 16)

P2, P3, V1's changed recipe and F-1088's C3 and C6 are the negative controls. Planned mutations, each a change of
`crates/rcfd-workspace/src/build.rs` at C, run once on a `git archive` copy of C in
`E:/projects/cfd/w49i-work/f1090-build-recipes-2d-blocks-scratch/mut`, made a git repository there so that `git diff
--stat` is shown before each run (one file) and reset after it, with `--target-dir target/mutation`, as `cargo test
--release --target-dir target/mutation -p rcfd-mcp --no-fail-fast --test build_mesh_2d_blocks_f1090 -- --test-threads=1`.
Their exact texts are fixed in the addendum before the first mutation run, each a change of the line or lines that do what
the second column says. Reach: every call of T goes through `Workspace::build_mesh`, which calls `build_family` (D1 to D5)
and, with `verify`, `verify_built` (D6).

| Id | Mutation | Reached by | Expected to be caught by |
|---|---|---|---|
| MV1 | D2 dropped: `nu` is not put into `physics.nu` (the build uses the schema's 0.01) | E1's build of `sst_channel.toml` (target y+ with `nu` 1/395) and R2 | E1, E2 |
| MV2 | `channel_2d_interface`'s counts are `nx`, `ny` only | P1's call of `channel_2d_interface` | P1 |
| MV3 | `grading` added to `wedge_2d`'s parameters | P3 (a)'s `grading` on `wedge_2d`; P2 (ii) | P3, P2 |
| MV4 | the path of `periodic_y` is `mesh.periodic_x` | E1's build of R3 | E1, E2 |
| MV5 | a materialised value is the call's value (null when left out), not the case's | P1's calls with `params` {} | P1 |
| MV6 | D6 dropped: `verify_built` counts `nx` and `ny` only | V1's verify of R7 and R8 | V1 |
| MV7 | D4 dropped for `physics.nu` (it maps to `/params`) | P3 (b)'s call at `/params/nu` | P3 |

MV1 is committed as `crates/rcfd-mcp/tests/build_mesh_2d_blocks_f1090.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release -p rcfd-mcp --target-dir target/mutation --test build_mesh_2d_blocks_f1090 e1_built_file_equals_the_generator_mesh`.
A mutation that is not caught by its expected check is recorded as not caught, with the printed rows that show its line was
reached; a mutation that does not compile is not a run.

## Decision rule

Done for F-1090 if every row of the checks table (P1 to P3, V1, E1, E2, E3, E3h, DC, G0, G1, DE, B1, N1f) holds in its one
registered run with no amendment of this ADR, the defaults are bit-identical (E1 to E3h, DC, G0, G1, DE, B1, N1f) and each
of MV1 to MV7 is caught by a registered check; partial otherwise. A mutation that does not compile, or a run not made, is
not a run and makes the item partial. A check that misses is recorded as a miss with its cause (for E1 to E3h a
diagnosis, never a tolerance) and is not run again; if it can only be corrected by an edit of an existing test, the work
stops there and reports. The golden re-record waits for the maintainer's word at the merge; that wait does not change the
verdict. Todo if the work does not pass the stop below.

## Not covered

The other generators (F-1091 to F-1098); the translator (F-1102), in which no family is enabled here; a case whose
`mesh.file` names a build recipe (ADR 0988 question 2); adaptation, refinement and the coarse pre-solve on a built file
(F-1095, F-1099), which E3 lists as out of scope where they refuse a K_file; the `nu` parameter on families that have no
wall layers; the Studio.

## Open questions for the maintainer

1. **`build_mesh_f1088.rs` C6 (a) names `box_2d` as a family that does not exist.** It must fail once `box_2d` is a family
   (b1). Options: (a) the one string `"box_2d"` at line 348 becomes `"box_3d"`, a generator that is not a family until
   F-1094, which will need the same edit; (b) C6 (a) takes, at run time, the first of the 16 names of
   `mesh.generator`'s enumeration (written in the test) that is not in `rcfd_workspace::build::FAMILIES`, falling back to
   `nope` when none is left, so the family items F-1091, F-1093, F-1094, F-1096 and F-1098 need no edit of it
   (recommended: one edit instead of six); (c) C6 is marked an ignored record and a corrected copy goes in T. Each is an
   edit of an existing test, which rule 2 does not allow an agent to make and which the lead cannot approve; not taken.
   On (a) or (b) the work resumes under this registration with no amendment, the edit in its own commit before C; on (c)
   or another answer, an amendment comes first.

## Addendum 1: stopped after the registration (2026-12-05)

The work stops here, as the lead's note to the brief says for any work that needs a change to an existing test (rule 2
has no exception): question 1. No code, no test and no mutation patch of F-1090 was written; nothing registered was run.
Checks made: `cargo test -p rcfd-cli --release --test docs_site` on the registration before its commit (2 passed). The registration is 8f7198540, alone. The registration stands
unamended; on the maintainer's answer (a) or (b) to question 1 the work resumes under it.

Size (agent), actual to this point: stopped; 0; 0; 1; about 330000.

### For the lead: roadmap entries

> Status of F-1090: todo.

> ADR 0999, 2026-12-05, todo: registered the five 2-D block families of build_mesh (their parameters, nu for the target y+, today's refusal texts) with E1 to E3 on 17 inventory cases and 12 registered ones; stopped before any code because the family box_2d makes F-1088's existing test C6 (a) fail, an edit rule 2 leaves to the maintainer (question 1).
