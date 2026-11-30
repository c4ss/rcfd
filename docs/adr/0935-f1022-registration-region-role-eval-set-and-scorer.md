# ADR 0935: F-1022 registration: an evaluation set of four meshes with ground-truth region roles, and a scorer

Status: **REGISTERED 2026-11-30, written before any code of F-1022 and before any run of its checks.** Before this text
nothing of F-1022 was written, compiled or run: the files under "What was read" were read and nothing else was done.
Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1022-region-role-eval-set.md` ([the brief](briefs/f1022-region-role-eval-set.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1022-region-role-eval-set`, at
the brief's commit e2943556 (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f1022-region-role-eval-set-scratch`. Roadmap item F-1022 (deps F-272), scoped by
[ADR 0932](0932-scoping-proposal-named-mesh-regions-and-region-setup-from-the-mcp-server.md) (key `region-role-eval-set`).

## The item

The acceptance of F-1022 (read from `docs/roadmap.json` by a script), binding:

> At least four meshes in a test-data folder, each with a ground-truth file naming every region's role (kind, the feature that uses it, its pair partner): a rotor sector with a rotational periodic pair and a blade wall, a 360-degree rotor-stator pair with a rotor cell zone and two interface patches, a solid blade with root and wetted node sets, and a CAD-style export whose regions carry only entity_<dim>_<tag> names; every mesh comes from rcfd's generators, its OpenFOAM writer or a hand-written file, and no third-party geometry is used without its licence named in the ADR; a scorer reads a role assignment as JSON and prints per-region correct, wrong and missing counts and the share correct; the score of the name guess (rcfd_io::common::guess_kind) is recorded as a baseline with no pass limit, and a recorded session of a real client, if made, is evidence, not a check.

Its clauses, as read here:

- **a1** at least four meshes in a test-data folder, each with a ground-truth file that names every region of the mesh
  (as an rcfd reader returns it) with its role: kind, feature, partner;
- **a2** the four named meshes: (i) a rotor sector with a rotational periodic pair and a blade wall; (ii) a 360-degree
  rotor-stator pair with a rotor cell zone and two interface patches; (iii) a solid blade with root and wetted node sets;
  (iv) a CAD-style export whose regions carry only `entity_<dim>_<tag>` names;
- **a3** every mesh comes from rcfd's generators, its OpenFOAM writer or a hand-written file; no third-party geometry
  (none is used here, so no licence is named);
- **a4** a scorer reads a role assignment as JSON and prints per-region correct, wrong and missing counts and the share
  correct;
- **a5** the score of `guess_kind` is recorded as a baseline with no pass limit;
- **a6** a recorded session of a real client, if made, is evidence, not a check. None is made by this work (no client is
  available to a background agent); a6 has no row.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); the roadmap entry of F-1022 (by a script); ADR 0932 (in
full). In `crates/rcfd-io/src/`: `common.rs` lines 100 to 200 (`guess_kind`, lines 131 to 146 at e2943556 of the file,
`cell_face_template`, `Shape`, `SurfaceGroup`, the head of `build_mesh`); `gmsh.rs` lines 1 to 60, 177 to 260 (the section
loop, `$PhysicalNames`), 338 to 392 (MSH 2 elements: tags physical then elementary), 424 to 512 (`group_names`, which makes
`entity_<dim>_<tag>` for an element without a physical tag, and `assemble`, which drops a single cell group named
`entity_...`); `openfoam.rs` lines 245 to 300 (`read_dir`: patch kind from `type`, `inGroups` or `guess_kind`; cyclic
partners) and 325 to 420 (`write_dir`); `lib.rs` lines 1 to 36; the head of `tests/gmsh_samples.rs` and the sample
`tests/data/hex_v2.2_ascii.msh` (lines 1 to 50, a file written by Gmsh 4.15.2). In `crates/rcfd-mesh/src/`: `gen.rs` lines
600 to 900 (`annulus_3d`, `annulus_3d_sector`, `annulus_block`, `annulus_3d_stage`); `fan_mesh.rs` lines 33 to 69
(`SectorSpec`), 340 to 420 (`build_sector_mesh`'s checks), 640 to 720 (the patch names `inlet`, `outlet`, `seam_lo`,
`seam_hi`, `hub`, `shroud`, `blade`, the rotational pair of angle `2 pi / n_blades` about +z, the cell zone `rotor`);
`edit.rs` lines 150 to 300 (`transform_mesh`, `merge_meshes`: points within `tol` welded, equal patch names combined, cell
zones kept with offset ids) and 565 to 616 (`merge_patches`, which needs two names); `mesh.rs` the struct `MeshTopology`
(lines 132 to 149, public fields), `Patch` (lines 29 to 44) and the list of public methods. `crates/rcfd-mesh/tests/fan.rs`
lines 1 to 110 (blade B of ADR 0065, `spec_small`). `crates/rcfd-api/src/sim.rs` lines 490 to 600 (the rotor and stator
blocks of `annulus_3d_cylindrical_interface`: two `annulus_3d` blocks, rotor `outer` against stator `inner`, cell zone
`rotor`). `.gitattributes` (text files are stored with LF). The class rows of [the tolerance
table](../process/tolerances.md); `sec_r` of `scripts/process_report.py`; the registration ADR 0920 and the proposal file
`docs/roadmap/proposals/0920-F-1016.json` for form.

No published source exists for the task (ADR 0932: no study measures how well a client labels mesh regions from text), so
the scorer is defined here from first principles (D4) and the baseline has no limit, as the acceptance says. The MSH 2.2
ASCII form written by D3 is the form the repository's reader reads (`gmsh.rs` above) and the Gmsh sample shows; no vendor
document is used. Arithmetic beforehand: the rotor and stator points on `r = 0.10` (D2) sit at azimuths `30 k` and
`11.25 + 22.5 j` degrees; `30 k = 11.25 + 22.5 j` has no integer solution (times 4: `120 k - 90 j = 45`, and 30 divides
the left side, not 45), so no point of one block is within `2 * 0.10 * sin(3.75 deg) = 0.013` of a point of the other at
that radius, and `merge_meshes` with `tol = 1e-9` welds none: the blocks stay disconnected.

## Design

Everything is new and opt-in: a new library module `rcfd_io::region_roles` (one line `pub mod region_roles;` and one doc
bullet in `crates/rcfd-io/src/lib.rs`), an example, a test file with a support module, and a data directory. No existing
function changes; nothing calls the module but the new test and example.

- **D1, the data directory** `crates/rcfd-io/tests/data/region_roles/`, holding for each mesh `<name>/` (an OpenFOAM
  `polyMesh` directory, files `points`, `faces`, `owner`, `neighbour`, `boundary`, `cellZones`) or `<name>.msh`, and
  `<name>.truth.json`. Names: `rotor_sector`, `rotor_stator_360`, `solid_blade`, `cad_export`.
- **D2, the meshes made from rcfd's generators** (code in `crates/rcfd-io/tests/region_roles_support/mod.rs`, shared by
  the test and the example through `#[path]`):
  - `rotor_sector`: `rcfd_mesh::fan_mesh::build_sector_mesh` on blade B of ADR 0065 (copied from `tests/fan.rs` lines 23
    to 38: 5 blades, `r_hub = 0.10`, `r_tip = 0.30`) with `SectorSpec { n_up: 2, n_chord: 4, n_down: 2, n_side: 3, n_mid: 1,
    n_span: 3, n_gap: 1, n_bl: 1, growth: 1.2, first_cell: Height(2e-3), trunc_le: 0.02, trunc_te: 0.01, include_blade:
    true }`, written by `rcfd_io::openfoam::write_dir`. If the generator refuses that spec, the fixed fallback is
    `spec_small(4, 4, 3)` of `tests/fan.rs` (lines 80 to 96); this choice is made by the refusal, not by any result.
  - `rotor_stator_360`: the rotor `annulus_3d(12, 2, 2, 0.05, 0.10, 0.05, 0.0, Uniform)` and the stator
    `annulus_3d(16, 2, 2, 0.10, 0.15, 0.05, 0.0, Uniform)` (the two blocks `sim.rs` builds for the cylindrical interface,
    with non-matching counts), each renamed through its public `MeshTopology` (rotor: `inner` to `hub` (wall), `outer` to
    `rotor_interface`, `zmin` to `inlet` (inlet), `zmax` to `outlet` (outlet), cell zone `rotor` of every cell; stator:
    `inner` to `stator_interface`, `outer` to `casing` (wall), `zmin` to `inlet`, `zmax` to `outlet`, cell zone `stator`;
    interfaces of kind generic) and rebuilt by `Mesh::from_topology`; the stator turned by `pi / 16` about +z
    (`edit::transform_mesh`, `Affine::rotation`); joined by `edit::merge_meshes(rotor, stator, 1e-9)` into one mesh of two
    disconnected blocks (arithmetic above), the two `inlet` and the two `outlet` patches combined by name; written by
    `write_dir`. 48 + 64 = 112 hexahedra.
- **D3, the hand-written files** (MSH 2.2 ASCII, written by functions of the support module, numbers in Rust's shortest
  repeating form `{:?}`):
  - `solid_blade.msh`: a twisted plate, chord 0.04 along local x, thickness 0.004 along local y, span 0.1 along z, 3 x 1 x
    4 hexahedra; the section at height `z` turned about z by `30 deg * z / 0.1`. `$PhysicalNames`: `3 1 "blade"`,
    `2 2 "root"` (the 3 quads at `z = 0`), `2 3 "wetted"` (the other 35 boundary quads). The root and wetted surfaces are
    the node sets: today a node set reaches rcfd only as a boundary face group of a Gmsh file (ADR 0932, problem 7), so the
    truth file gives them the entity `node_set` and the scorer matches them to the patches of the same name.
  - `cad_export.msh`: the mesh of `rotor_stator_360` written without `$PhysicalNames` and with physical tag 0, so the
    reader names every region `entity_<dim>_<tag>`. Elementary tags: volume 1 the rotor cells, volume 2 the stator cells;
    surfaces 1 `hub`, 2 `rotor_interface`, 3 `stator_interface`, 4 `casing`, 5 the rotor's part of `inlet`, 6 the stator's
    part of `inlet`, 7 and 8 the same of `outlet` (a CAD export gives each face of each body its own entity). The hexahedron
    node order is derived from each cell's faces: one face as the base loop, the node joined to each base node by an edge
    of a side face as its top node (`cell_face_template`'s HEX: base `[0, 1, 2, 3]`, top `[4, 5, 6, 7]`, sides join `i`
    to `i + 4`), the base reversed if the volume `(b1 - b0) x (b3 - b0) . (t0 - b0)` is negative.
- **D4, the scorer** (`rcfd_io::region_roles`). A truth file is JSON `{form: 1, mesh, file, reader, made_by, regions: [
  {name, entity, kind, feature, partner} ]}`; an assignment is JSON `{regions: [ {name, kind, feature, partner} ]}`
  (extra fields ignored, so a truth file is also an assignment). `entity` is one of `patch`, `cell_zone`, `face_zone`,
  `node_set`; `kind` one of `wall`, `inlet`, `outlet`, `symmetry`, `empty`, `periodic`, `interface`, `rotor_zone`,
  `stator_zone`, `solid_zone`, `fixed_support`, `load_surface`; `feature` one of `boundaries`, `mesh.periodic_pairs`,
  `mesh.interfaces`, `sources`, `solid.materials`, `solid.node_sets`, `none` (the case keys of ADR 0932's data model,
  layer 3); `partner` a region name or null. A value outside these lists, malformed JSON or a name given twice is refused
  with an error that names it. Per truth region: **correct** when the assignment has the name and its kind, feature and
  partner all equal the truth's; **wrong** when it has the name and any of the three differs (the differing fields are
  printed); **missing** when it does not have the name. An assigned name that is not a truth region is counted as
  **unknown** and is not in the share. Share correct = correct / number of truth regions. The report prints one line per
  truth region and a summary line `correct C wrong W missing M unknown U share S`. `coverage(truth, mesh)` lists the
  region names of the mesh (patches, cell zones, face zones) that the truth does not name, and the truth names the mesh
  does not have (a `node_set` entry is looked up among the patches).
- **D5, the baseline.** `guess_kind_assignment(names)` applies `guess_kind` to each patch name: `Wall`, `Inlet`, `Outlet`,
  `Symmetry`, `Empty` give the kinds `wall`, `inlet`, `outlet`, `symmetry`, `empty` with feature `boundaries` and no
  partner; `Generic` gives no entry. Cell zones, face zones and node sets get no entry (`guess_kind` is a patch guess).
  Expected beforehand from the names of D2 and D3 (the arithmetic of the guess, not a limit): `rotor_sector` 2 of 8
  (`inlet`, `outlet`), `rotor_stator_360` 2 of 8, `solid_blade` 0 of 3, `cad_export` 0 of 10; 4 of 29 in all.
- **D6, the example** `crates/rcfd-io/examples/region_role_eval.rs`: `write <dir>` writes the set (used once to make
  the committed files), `score <truth.json> <assignment.json>` prints the report of D4, `baseline <truth.json>...` reads
  each truth's mesh and prints the report of D5's assignment.

The roles of the truth files (kind / feature / partner), fixed here:

| Mesh | Region (entity) | Role |
|---|---|---|
| `rotor_sector` | `inlet`, `outlet` (patch) | `inlet` / `outlet`, `boundaries`, none |
| | `seam_lo`, `seam_hi` (patch) | `periodic`, `mesh.periodic_pairs`, each the other's partner |
| | `hub`, `shroud`, `blade` (patch) | `wall`, `boundaries`, none |
| | `rotor` (cell_zone) | `rotor_zone`, `sources`, none |
| `rotor_stator_360` | `hub`, `casing` (patch) | `wall`, `boundaries`, none |
| | `inlet`, `outlet` (patch) | `inlet` / `outlet`, `boundaries`, none |
| | `rotor_interface`, `stator_interface` (patch) | `interface`, `mesh.interfaces`, each the other's partner |
| | `rotor` (cell_zone) | `rotor_zone`, `mesh.interfaces`, none |
| | `stator` (cell_zone) | `stator_zone`, `none`, none |
| `solid_blade` | `blade` (cell_zone) | `solid_zone`, `solid.materials`, none |
| | `root` (node_set) | `fixed_support`, `solid.node_sets`, none |
| | `wetted` (node_set) | `load_surface`, `solid.node_sets`, none |
| `cad_export` | `entity_3_1`, `entity_3_2` | as `rotor`, `stator` above |
| | `entity_2_1` to `entity_2_8` | as `hub`, `rotor_interface` (partner `entity_2_3`), `stator_interface` (partner `entity_2_2`), `casing`, `inlet`, `inlet`, `outlet`, `outlet` |

## Checks

Tests in the new file `crates/rcfd-io/tests/f1022_region_role_eval.rs`: T1 `eval_set_ground_truth_names_every_region`,
T2 `eval_set_covers_the_four_required_meshes`, T3 `eval_set_files_regenerate_from_rcfd_code`, T4
`scorer_counts_correct_wrong_missing_and_share`, T5 `scorer_refuses_malformed_input`, T6
`coverage_reports_unnamed_and_absent_regions`, T7 `guess_kind_baseline_is_recorded`. Every row prints its value and
"met" or "MISSED"; each test asserts at its end.

The registered runs, once each, in the worktree with `CARGO_TARGET_DIR` in the scratch folder and `CARGO_BUILD_JOBS=8`,
after `python scripts/fmt_check.py rcfd-io` and `cargo clippy -p rcfd-io --release --all-targets -- -D warnings`:

- R1: `cargo test -p rcfd-io --release --test f1022_region_role_eval -- --test-threads=1 --nocapture`.
- R1b: `cargo run -p rcfd-io --release --example region_role_eval -- score <dir>/rotor_stator_360.truth.json <dir>/rotor_stator_360.truth.json`
  and `... -- baseline <dir>/*.truth.json` (the four, `<dir>` the data directory).
- R2: `cargo test -p rcfd-io --release --lib`; `cargo test -p rcfd-io --release --test gmsh_samples`;
  `cargo test -p rcfd-api --release --test baseline_hashes`.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1 | a1 | T1: at least 4 truth files; each mesh read by `openfoam::read_dir` or `gmsh::read_file`; `coverage` of D4 lists no region of the mesh absent from the truth and no truth name absent from the mesh; every truth region has kind, feature and entity | 4 or more meshes, 0 differences | the acceptance of F-1022 (a1) | 4 meshes, 0 | 1 | code verification |
| C2a | a2 (i) | T2: `rotor_sector` truth has two `periodic` patches each the other's partner and a `wall` patch `blade`; in the mesh read, `blade` has faces with centre radii in `[0.10, 0.30]`, the seams have equal face counts, and the rotation by `+2 pi / 5` or by `-2 pi / 5` about z (the one with the smaller worst case) maps every `seam_lo` face centre within `1e-8 * 0.30` of a `seam_hi` face centre | as stated; `1e-8` relative | the acceptance (a2); tolerance table, "Same discrete problem by two routes" (`<= 1e-8`) | holds; about 1e-16 | 1e8 (reported) | code verification |
| C2b | a2 (ii) | T2: `rotor_stator_360` truth has one `rotor_zone` cell zone and two `interface` patches each the other's partner; in the mesh read, the cell zones `rotor` and `stator` partition the cells, rotor cell centres have `r < 0.10` and stator's `r > 0.10`, the points' azimuths fill each of 12 bins of 30 degrees, and the two interface patches have faces | as stated | the acceptance (a2) | holds | 1 | code verification |
| C2c | a2 (iii) | T2: `solid_blade` truth has a `solid_zone` cell zone, a `node_set` `root` of kind `fixed_support` and a `node_set` `wetted` of kind `load_surface`; in the mesh read, the zone `blade` holds every cell, every `root` face centre has `abs(z) <= 1e-12`, and `root` and `wetted` together hold every boundary face | as stated | the acceptance (a2) | holds | 1 | code verification |
| C2d | a2 (iv) | T2: `cad_export.msh` has no `$PhysicalNames`; every region of the mesh read matches `entity_<2 or 3>_<integer>` | as stated | the acceptance (a2) | holds | 1 | code verification |
| C3 | a3 | T3: the code of D2 and D3 makes every mesh file again (into `CARGO_TARGET_TMPDIR`), and each equals the committed file token by token: words exact, numbers within `abs(a - b) <= 1e-12 * max(1, abs(a))` (so that a last-bit difference of a platform's sine does not fail the check on another machine); the data directory holds no file but these and the four truth files | 0 differing tokens, 0 other files | the acceptance (a3); tolerance table, "Same discrete problem by two routes" (`<= 1e-12` where only rounding separates the two) | 0 | 1 | code verification |
| C4a | a4 | T4: a 5-region truth and an assignment with 2 correct, 1 wrong kind, 1 wrong partner, 1 missing and 1 name not in the truth: correct 2, wrong 2, missing 1, unknown 1, share 0.4 exactly; the report has one line per truth region, the wrong ones naming the differing field, and the summary line | exact counts, as stated | the acceptance (a4); D4 | exact | 1 | code verification |
| C4b | a4 | R1b: the example scores `rotor_stator_360.truth.json` against itself: 8 lines, `correct 8 wrong 0 missing 0 unknown 0 share 1` | as stated | the acceptance (a4) | as stated | 1 | code verification |
| C5a | a5 | T7: `guess_kind_assignment` on the names `inlet_main`, `outlet`, `side_wall`, `hub`, `symmetry_plane`, `frontAndBack` gives exactly `inlet`, `outlet`, `wall`, no entry, `symmetry`, `empty`, each with feature `boundaries` and no partner | as stated | the acceptance (a5, the baseline is `guess_kind`'s); D5 | as stated | 1 | code verification |
| C5b | a5 | T7 and R1b: the baseline's correct, wrong, missing and share per mesh and over the four, printed and recorded; T7 asserts only that the counts of each mesh sum to its truth regions | none (recorded); counts sum | the acceptance (a5: no pass limit) | 4 of 29 (D5) | none | code verification |
| N1 | a4 | T4, negative control: the name not in the truth is counted as unknown and as neither correct nor wrong | as stated | D4 | as stated | 1 | code verification |
| N2 | a1 | T6, negative control: the `rotor_stator_360` truth without `rotor` gives coverage `rotor` unnamed; with an added region `ghost` gives `ghost` absent; unchanged gives nothing | as stated | the acceptance (a1, "every region") | as stated | 1 | code verification |
| N3 | a4 | T5, negative control: malformed JSON, the kind `blade`, the feature `boundary`, and a name given twice are each refused with an error that names the value | each refused | D4 | each refused | 1 | code verification |
| B1 | defaults | `git diff e2943556 --stat` lists only: this ADR, `docs/roadmap/proposals/0935-F-1022.json`, `crates/rcfd-io/src/lib.rs` (one module line, one doc bullet), `crates/rcfd-io/src/region_roles.rs`, the example, the test file, its support module, the mutation patch and the data directory | as stated | the brief (owned files); rule 3 | as stated | 1 | unchanged default output |
| B2 | defaults | R2: `rcfd-io --lib` and `gmsh_samples` pass, none edited | pass | rule 3; rule 7 | pass | 1 | unchanged default output |
| B3 | defaults | R2: `baseline_hashes` passes | pass | rule 3; tolerance table, "Bit-identity of default output" | pass | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case. The margin of C2a is wide because the
two routes (the generator's points and their rotation) differ only by rounding; it is reported, not tuned.

Beside these, by rule 7: `cargo test -p rcfd-cli --release --test docs_site` (this ADR is under `docs/`),
`python scripts/roadmap_proposals.py check` on the proposal file, and `python scripts/process_report.py --check`. Each is
made once; an output already shown is not made again.

## Negative controls and planned mutations

The negative controls are N1 to N3 above. The mutations, of `crates/rcfd-io/src/region_roles.rs`:

| Id | Mutation | Must be caught by |
|---|---|---|
| MU1 (committed, rule 16) | `score`: a region is correct when its kind alone matches (feature and partner not compared) | C4a |
| MU2 | `score`: a truth region absent from the assignment counted as wrong instead of missing | C4a |
| MU3 | `score`: the share taken over the assigned regions instead of all truth regions | C4a |
| MU4 | `guess_kind_assignment`: `Generic` mapped to `wall` instead of no entry | C5a |
| MU5 | `coverage`: cell zones of the mesh not compared (patches only) | N2 |
| MU6 | the vocabulary check of the assignment removed (any kind accepted) | N3 |

MU1 is committed as `crates/rcfd-io/tests/f1022_region_role_eval.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release -p rcfd-io --target-dir target/mutation --test f1022_region_role_eval scorer_counts_correct_wrong_missing_and_share`.

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, made a git repository, by exact text replacement (each old text checked to occur once),
the source restored before the next, all built in the copy's `target/mutation`. Before each run `git diff --stat` in the
copy shows the changed source; a mutant that does not compile is not a run and is reported. Each mutant runs once
`cargo test --release -p rcfd-io --target-dir target/mutation --test f1022_region_role_eval --no-fail-fast -- --test-threads=1`.
MU1 is applied by `git apply` of the committed patch and its first line's command is run in the copy. MU0, the copy
without a mutation, is run first in the same way and must pass. Every committed `crates/*/tests/*.mutation.patch` is
checked to still apply to the branch head (`git apply --check`).

## Size

Size (agent): done; 0; 0; 2; 110000

(Expected done: the work is new data, a scorer and checks of the data's own construction, with no solver change. No
further registration and no heavy run. Two questions for the maintainer, of scope. Bytes read: about 110000.)

## Decision rule

- **done** for F-1022: every clause holds in its registered run (every row C1 to N3 met) with no amendment of this
  registration; the defaults are bit-identical (B1 to B3); and each of MU1 to MU6 is caught by the check it must be caught
  by.
- **partial**: otherwise, with the new tests built and the defaults bit-identical: a check missed (recorded as a miss with
  its number and cause, held by rule 2 as a `*_known_miss` record after an amendment), a check met only after an
  amendment, a check not run or not decided, or a mutation not caught.
- **todo**: the code does not build, or a default (B1 to B3) changes.

## What is not covered

- A recorded session of a real client (a6): none is made; the set is ready for one.
- The score of `inspect_mesh`'s suggestions: F-1023's, which ADR 0932 makes depend on this set.
- Meshes from the Fluent reader, polyhedral or tetrahedral cells, and face zones: none of the four has a face zone, so the
  `face_zone` entity is in the vocabulary and in `coverage` but no truth uses it.
- A solid case run on `solid_blade.msh`: the node sets are named regions here; selecting them in the solid case is F-1028.

## Open questions for the maintainer

1. **The role vocabulary.** The kinds and features of D4 are a fixed list, the case keys of ADR 0932's layer 3. Options:
   (a) keep the list in `region_roles.rs` and extend it with each item that adds a feature (recommended: a scorer needs a
   closed list to call a label wrong); (b) derive it from `case_schema()` and the solid schema, which ties the eval set
   to `rcfd-api` (a crate `rcfd-io` cannot depend on). Taken on the maintainer's standing instruction of 2026-11-11 (take
   the recommendation): (a).
2. **More meshes.** Options: (a) the four of the acceptance now, more when F-1023's suggestions are scored (recommended);
   (b) add now a Fluent-read mesh and a mesh with face zones. This is scope, so it is listed and not taken.

## Amendment 1 (2026-11-30): the sector spec of D2, refused by the generator

Written and committed before any run of a registered check, after the first run of the example's `write` (which makes the
data, and is not a check). That run stopped at D2's `rotor_sector`: `build_sector_mesh` refused the registered spec and
then the registered fallback. The fallback's refusal, as printed: `FanError { path: "n_span", message: "3 cells cannot hold
2+2 boundary-layer cells" }`. The cause of both is in `graded_cells` (`crates/rcfd-mesh/src/fan_mesh.rs` lines 162 to
177, read after the refusal): a radial line walled at both ends needs `n >= 2 n_bl` cells, and with `n = 2 n_bl` its
boundary-layer cells must fill the length exactly. The registered spec has `n_gap = 1` with `n_bl = 1` (needs 2), and the
fallback, which this registration took for `spec_small(4, 4, 3)`, has `n_span = 3` with `n_bl = 2` (needs 4). This is a
defect of the set-up (rule 2), not a result.

Correction, derived from that condition: `n_gap = 3` (`2 n_bl + 1`, so one cell is fitted between the two layer cells:
the tip gap `0.01` less the layer cells `2 * 2e-3` leaves `0.006 > 0`); every other field of the registered spec
unchanged (`n_span = 3` already holds `2 + 1`; `n_up`, `n_chord`, `n_down` hold their one or two layer cells; `n_side = 3
> n_bl = 1`). The fallback is dropped: if the corrected spec is refused, that is recorded as a defect of the set-up and
corrected by a further amendment before any check runs. No limit, check, mutation or decision rule changes; the
`rotor_sector` truth rows of D2 stand (the patch names are the generator's).

## Amendment 2 (2026-11-30): the sector spec of D2 again, as an ordered list fixed before the next build

Written and committed before any run of a registered check, after the second run of the example's `write`. The spec of
Amendment 1 was refused: `FanError { path: "n_chord", message: "cannot fit 2 cells of geometric growth into the remaining
length 7.560560355518048e-2 after the boundary layers" }`. Cause, read in `graded_cells` (`fan_mesh.rs` lines 216 to 225)
after the refusal: between the layer cells, `n_mid >= 2` cells are fitted by a growth ratio searched only in
`[0.02, 30]`, each cell at most its wall's start size `h1 g^n_bl` times a power of that ratio; with two cells of at most
`2.4e-3` each the chord line cannot hold `0.0756`. One fitted cell (`n_mid = 1`) is uniform and always fits. The same
bound applies to the pitchwise lines of `wall_line` (lines 267 to 294, one wall): with `n_side = 3` the two fitted cells hold
at most `2.4e-3 * (1 + 30) = 0.074`, less than the half pitch at the shroud (`0.31 * 2 pi / 5 / 2 = 0.097`, less the half
blade thickness), so `n_side = 3` would be refused next.

Correction: the spec is the first of this ordered list that `build_sector_mesh` accepts; the order is fixed here, before
the next build, and the choice depends only on the generator's acceptance, never on a check:

- S1 (derived): the spec of Amendment 1 with `n_chord = 3` (`2 n_bl + 1`, one fitted cell) and `n_side = 4` (three fitted
  cells: `2.4e-3 * (1 + 30 + 900)` far exceeds the half pitch);
- S2: `n_up 4, n_chord 6, n_down 4, n_side 6, n_mid 2, n_span 5, n_gap 3, n_bl 1, growth 1.2, Height(2e-3)`, truncations
  as registered;
- S3: `spec_small(10, 12, 16)` of `crates/rcfd-mesh/tests/fan.rs` (line 80, with `n_bl 2`, `n_gap 7`, `Height(1e-3)`),
  which that file builds (line 279).

The test and the example use the same list, so the committed files and the regenerated ones are made by the same spec.
If none is accepted, that is recorded and corrected by a further amendment before any check runs. No limit, check,
mutation or decision rule changes.

## Amendment 3 (2026-11-30): C2a's radius condition, a defect of the check found by R1

Written and committed after the registered run R1 (logged in the scratch folder as `r1.log`) and before any corrected
run. In R1 every row was met except C2a, recorded here as a miss with its numbers: "blade faces 27 with radii in [0.10,
0.30] false"; the other parts of C2a were met (the pair in the truth, the blade wall in the truth, seam faces 42 and 42,
worst rotated distance `2.2247955386312803e-16` against the limit `3e-9`).

Diagnosis, on the scratch copy (a throwaway test, not committed): of the 27 `blade` faces, 2 have centre radii below
0.10 (the smallest `9.73025930113765e-2`), and the nodes of all 27 lie in `[9.999999999999999e-2, 3.0000000000000004e-1]`,
that is on `[0.10, 0.30]` to one unit in the last place. A face whose corners lie on the cylinder `r = 0.10` and span an
angle `d` in theta has its centre at about `0.10 cos(d / 2)`, inside the cylinder (the hub's 60 faces, all nodes at
`r = 0.10`, have centres down to `9.39e-2`). The check took face centres for a property of the surface's nodes; the
mesh is as the generator makes it. This is a defect of the check (rule 2), not of the mesh.

Correction: the existing test `eval_set_covers_the_four_required_meshes` is kept as the ignored record
`eval_set_covers_the_four_required_meshes_known_miss`, its limit intact. A corrected test
`eval_set_covers_the_four_required_meshes_corrected` holds C2a to C2d unchanged except one condition of C2a: every node of
every `blade` face has a radius in `[0.10 (1 - 1e-12), 0.30 (1 + 1e-12)]` (tolerance table, "Same discrete problem by two
routes", `<= 1e-12` where only rounding separates the two; the generator puts the blade's root and tip nodes on the radii
0.10 and 0.30). It runs once, R1c: `cargo test -p rcfd-io --release --test f1022_region_role_eval eval_set_covers_the_four_required_meshes_corrected -- --exact --nocapture`.
By the decision rule, an amendment makes the item partial whatever R1c gives.

## Addendum 1: results (2026-11-30)

Commits: 1f47ae44 (this registration, alone), 39e22803 (amendment 1), f1fb9fc5 (amendment 2), cb08f916 (the code, the
data and the tests), 1bac94c3 (the committed mutation MU1), b3c34436 (amendment 3, after R1), f5d1b404 and 61ee9e84 (the
known-miss record and the corrected test; the second rewrites one condition as a range for clippy, before R1c). Each
registered run was made once, with `CARGO_TARGET_DIR` in the scratch folder and `CARGO_BUILD_JOBS=8`; logs `r1.log`,
`r1c.log`, `r1b.log`, `r2.log`, `mutants.out` and `mutants.log` in `f1022-region-role-eval-set-scratch`. The sector mesh
is spec S1 of amendment 2 (369 cells); `rotor_stator_360` has 112 cells, `solid_blade` 12; the committed data is about
110 kB.

| Id | Limit | Measured | Met |
|---|---|---|---|
| C1 | 4 or more meshes, 0 differences | 4 truth files; 8, 8, 3 and 10 regions, none unnamed or absent, roles filled | yes |
| C2a (R1) | as stated | pair and blade wall in the truth, seams 42 and 42, worst rotated distance `2.2247955386312803e-16` (limit `3e-9`); blade face centre radii in `[0.10, 0.30]`: false (2 of 27 centres below 0.10, smallest `9.73025930113765e-2`) | **no** (held as `eval_set_covers_the_four_required_meshes_known_miss`) |
| C2a (R1c, amendment 3) | node radii in `[0.10, 0.30]` to `1e-12` | 108 blade face nodes in range; the rest as in R1 | yes |
| C2b | as stated | one rotor zone, interface pair partnered, zones partition 112 cells, rotor inside and stator outside `r = 0.10`, 12 of 12 azimuth bins, both interface patches with faces (R1 and R1c) | yes |
| C2c | as stated | solid zone, root and wetted node sets in the truth; zone holds 12 of 12 cells, 3 root faces at `z = 0`, root + wetted = 38 of 38 boundary faces (R1 and R1c) | yes |
| C2d | as stated | no `$PhysicalNames`, 10 regions, all `entity_<dim>_<tag>` (R1 and R1c) | yes |
| C3 | 0 differing tokens, 0 other files | 14 mesh files regenerated, 0 differing tokens; 18 files in the directory, none other, none lacking | yes |
| C4a | exact counts | correct 2, wrong 2, missing 1, unknown `zz`, share 0.4; per-region outcomes and report lines as stated | yes |
| C4b | as stated | R1b: 8 lines, `correct 8 wrong 0 missing 0 unknown 0 share 1` | yes |
| C5a | as stated | 5 entries as stated (`hub` none) | yes |
| C5b | none (recorded) | `rotor_sector` 2 of 8 (0.25), `rotor_stator_360` 2 of 8 (0.25), `solid_blade` 0 of 3, `cad_export` 0 of 10; 4 of 29 (0.1379) in all, as expected in D5; no wrong labels, every other region missing | recorded |
| N1 | as stated | `zz` only as unknown | yes |
| N2 | as stated | unchanged: none; without `rotor`: `rotor` unnamed; with `ghost`: `ghost` absent | yes |
| N3 | each refused | malformed JSON, kind `blade`, feature `boundary`, `a` twice: each refused, naming it | yes |
| B1 | as stated | `git diff e2943556 --stat`: 25 files, all of the list (this ADR, `lib.rs` +2 lines, `region_roles.rs`, the example, the test file, its support module, the patch, the data directory); the proposal file follows in the commit of this addendum | yes |
| B2 | pass | `rcfd-io --lib` 24 passed; `gmsh_samples` 1 passed | yes |
| B3 | pass | `baseline_hashes` 3 passed, 1 ignored (existing) | yes |

Mutations, on one `git archive` copy of 61ee9e84 in `target/mutation`; MU0 passed (7 passed, the known-miss record
ignored); every mutant compiled:

| Id | Caught by | Result |
|---|---|---|
| MU1 | C4a | caught (correct 3, wrong 1, share 0.6); also by `git apply` of the committed patch and its `expect-fail` command (exit 101) |
| MU2 | C4a | caught (wrong 3, missing 0) |
| MU3 | C4a | caught (share 0.5) |
| MU4 | C5a | caught (6 entries) |
| MU5 | N2 | caught (N2 and C1 both missed: cell zones reported absent) |
| MU6 | N3 | caught (kind `blade` accepted) |

All 143 committed `crates/*/tests/*.mutation.patch` files apply to the branch head (`git apply --check`). fmt
(`scripts/fmt_check.py rcfd-io`) and clippy (`-p rcfd-io --release --all-targets -D warnings`) clean before R1 and again
before R1c.

Deviations: three amendments. Amendments 1 and 2 corrected the sector spec of D2 before any check ran (the generator
refused the registered spec and its fallback, then the first correction); amendment 3 corrected C2a's radius condition
after R1 missed on face centres, a defect of the check (diagnosis above). Not run: a session of a real client (a6). Actual
size: partial; 0 further registrations; 0 heavy runs; 2 questions; about 130000 bytes read.

Decision by the registered rule: **partial**. Every check holds in its final run, the defaults are bit-identical and six
of six mutations are caught, but the rule asks for every clause to hold with no amendment, and C2a held only after
amendment 3 (and the set-up needed amendments 1 and 2).

## For the lead: roadmap entries

> Proposed status: partial.

> ADR 0935, 2026-11-30, partial: four meshes with ground-truth region roles (rotor sector from the fan generator, 360-degree rotor-stator pair from two annulus blocks, both by the OpenFOAM writer; a hand-written twisted solid blade and a CAD-style export with entity names only) and the scorer rcfd_io::region_roles; files regenerate from code with 0 differing tokens; the guess_kind baseline scores 4 of 29 (no limit); six of six mutations caught; C2a met only after amendment 3 (blade face centres lie inside the hub cylinder), and the sector spec needed amendments 1 and 2.

> Gap: Every check holds, but C2a held only after amendment 3 (its first condition put on face centres, which lie inside the cylinder) and the sector spec only after amendments 1 and 2; by the registered rule the item is partial. The maintainer may accept the set as it stands (no further code is expected) or ask for a clean re-registration; no recorded session of a real client was made.

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): question 1: option (a), the vocabulary stays in region_roles.rs. Question 2: option (a), more meshes when F-1023's suggestions are scored. The partial status is answered with ADR 0939, ADR 0935's checks run again in their corrected form from the start (rule 13).

Merged at 1cd4538a.
