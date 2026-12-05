# ADR 1021: F-1029 registration: the case key mesh.periodic_pairs for periodic pairs on mesh files and recipes

Status: **REGISTERED 2026-12-05, written before any code of F-1029 and before any run of its checks.** Before this text
nothing of F-1029 was compiled or run: the files under "What was read" were read, the branch was at e772fb1f (the brief's
commit: main with the done F-1091 and F-1097 branches merged locally, the fixed base of this work), and `df -h /e` gave
448 GB free on E:. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1029-periodic-pairs-case-key.md` ([the brief](briefs/f1029-periodic-pairs-case-key.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1029-periodic-pairs-case-key`,
based on e772fb1f. Scratch folder `E:/projects/cfd/w49i-work/f1029-periodic-pairs-case-key-scratch`, with
`CARGO_TARGET_DIR` its `target`, `CARGO_BUILD_JOBS=8`, and `TMP` and `TEMP` its folder `tmp`.

Size (agent): done; 0; 0; 2; 420000

## The item

The acceptance of F-1029, read from `docs/roadmap.json` by a script, in clauses:

- **a1** An optional named table `mesh.periodic_pairs.<name>` {a, b, type = rotational or translational, origin, axis,
  angle or offset, tolerance} makes two patches of a mesh file or recipe a periodic pair through
  `Mesh::set_periodic_rotation` or `set_periodic`.
- **a2** A pair whose faces do not match within the tolerance is refused before the run with the worst mismatch and its
  place.
- **a3** The `annulus_3d_sector` mesh written to a file without its pair and paired by the key gives the generator's mesh
  geometry to 1e-12 and its steady laminar run within a limit registered before the run.
- **a4** F-746's implicit mode applies to these pairs unchanged.
- **a5** The schema golden gains only the new keys; that golden edit is additive and needs the maintainer's approval.
- **a6** Every limit not stated here is registered before the run; every new key is optional, a case without it keeps its
  bits and its case hash, and generator meshes give identical results.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, before any other work. The roadmap entries of F-1029, F-1025,
F-1027, F-1091, F-107 and F-746 (by a script). [ADR 0932](0932-scoping-proposal-named-mesh-regions-and-region-setup-from-the-mcp-server.md)
in full (the data model's layer 3 names `mesh.periodic_pairs.<name>` {a, b, type, origin, axis, angle or offset,
tolerance}; its answer Q8 (a) puts the key under `mesh`). The registration
[ADR 1008](1008-f1091-registration-build-recipes-of-the-annulus-and-pipe-family.md) lines 1 to 260 for the form, and
[ADR 0637](0637-f303-registration-sliding-interface-in-the-case-tree.md) lines 60 to 80 (read 5: an optional table keeps
the data, text and hash of every case that does not write it).

At e772fb1f: `crates/rcfd-mesh/src/mesh.rs` lines 20 to 48 (`PatchKind`, `Patch`), 132 to 162 (`MeshTopology`, `Mesh`),
688 to 724 (`set_periodic` sets one side's kind `Cyclic` and partner and clears its rotation; `set_periodic_rotation(a, b,
origin, axis, angle)` sets both sides, `b` being `a` rotated by `angle` radians right-handed about the unit axis through
`origin`, and `a` gets the rotation, `b` its inverse) and 786 to 826 (`content_hash`: points, faces, owner, neighbour,
patch names, starts and sizes, zones; not the kind, partner or rotation); `crates/rcfd-mesh/src/gen.rs` lines 690 to 762
(`annulus_3d_sector`: patches inner, outer, zmin, zmax as walls, theta_min and theta_max generic, then
`set_periodic_rotation("theta_min", "theta_max", [0; 3], [0, 0, 1], angle)`) and 280 to 316 (`box_2d_graded`:
`set_periodic("xmin", "xmax")` then `set_periodic("xmax", "xmin")`); `crates/rcfd-fv/src/geometry.rs` lines 60 to 272
(the solver's face matching `periodic_map`: equal face counts, the partner's face centre nearest to the transformed centre,
the transform the stored rotation or the shift between the two patches' mean face centres, a tolerance of
`1e-6 max(|shift| or 1e-30, V^(1/3))`, each partner used once); `crates/rcfd-api/src/sim.rs` lines 640 to 1000
(`build_mesh`, `build_untransformed_mesh`: the file branch reads the mesh file, a recipe, a native file, Exodus or CalculiX,
applies `mesh.scale`, and returns; `[mesh.transform]` comes after), and the `annulus_3d_sector` branch (the angle is
`sector_angle.to_radians()`); `crates/rcfd-api/src/mesh_transform.rs` in full (the optional table, `check`, `check_raw` for
an angle given as a unit string, MT101 skips the `mesh` settings, `periodic_conflict` refuses a rotation that moves a
rotational pair's axis); `crates/rcfd-core/src/settings.rs` lines 1 to 380, 430 to 520, 555 to 800 (`Schema::optional`
asserts an object; an absent optional field stays out of the data, the hash and `required`; `get` of a path into it reads
defaults; `set` creates it; `Named` defaults to `{}`); `crates/rcfd-api/src/case.rs` lines 39 to 110, 160 to 260, 346 to
360, 480 to 600 (`check_json`, `semantic_errors` run at parse; the list of module checks ends with
`mesh_transform::check`); `crates/rcfd-api/src/schema.rs` lines 60 to 330 (the `mesh` object; `sliding` is its last field);
`crates/rcfd-api/src/regions.rs` lines 1 to 50 (a `Schema::named` collection); `crates/rcfd-io/src/recipe.rs` lines 1 to
150 and 600 to 640 (form 1; steps act before `mesh.scale`; a periodic patch is not split); `crates/rcfd-io/src/native_mesh.rs`
the names of its public functions and `NativeMesh` (lines 105 to 118); `crates/rcfd-api/src/mesh_preview.rs` lines 120 to
175, `refine.rs` lines 90 to 125, `service.rs` lines 450 to 470 (none builds a file mesh other than through `build_mesh`);
`crates/rcfd-fv/src/pimple.rs` lines 244 to 277 and 4060 to 4100 (`PimpleSettings::rotational_periodic_implicit`, the
opt-in of ADR 0664, F-743, which F-746 (todo) is to make a default or a case key; it acts on every patch with a rotation);
`crates/rcfd-api/tests/f885_outer_stall.rs` lines 560 to 630 (setting it on `Simulation::pimple_solver_mut`).

The existing tests that pin the flow case schema, the case hashes or periodic pairing, read before this registration:
`case_hashes_w48u.rs` lines 1 to 420 (H1: settings hash, `to_toml`, `to_json_string` and mesh hash of every case file and
doc block against the record R0, after removing eight keys at their defaults; a new key in the data of every case would
change the text columns, an optional table does not); `baseline_hashes.rs` lines 1 to 102; `case_schema_page.rs` in full
(P1: every table of the schema named on `docs/case-schema.md`; P2: every dotted key there resolves); `mesh_transform_w48u.rs`
lines 200 to 230 (K3); `feature_registry_f1108.rs` lines 1 to 70 and `crates/rcfd-api/src/features.rs` lines 520 to 575
(A2: every flow table is a feature or below a not-feature; `mesh` is a not-feature of `rules/feature_registry.json`, so
`mesh.periodic_pairs` is covered without an edit of the registry or its reader); `list_features_f1026.rs` lines 1 to 60
(L4 walks the catalogue's paths against the schema; a new table adds no catalogue path); `ui_metadata_adr0730.rs` lines 1 to
222 and `ui_byte_identity_adr0730.rs` lines 1 to 60 (they compare the live export, never a recording);
`rules_w19c.rs` lines 380 to 600 (E2 evaluates every TOML literal of a test source that holds `[mesh]` or `generator` and
every fenced `toml` block of `docs/case-schema.md`, skipping templates with `{}`, texts that do not parse and meshes that do
not build); `native_mesh_f1087.rs` lines 100 to 120 and 640 to 665; `physics_schema.rs` lines 570 to 600; `registers.rs`
lines 55 to 70; `sgs_tree.rs` lines 250 to 275; `turb_models.rs` lines 220 to 240; `w48v_adaptive_correctors.rs` lines 55
to 70 (each reads named parts of the live JSON schema); `crates/rcfd-cli/tests/ui_cli_adr0730.rs` lines 1 to 40 (the live
export); `crates/rcfd-io/tests/gmsh_periodic_f1025.rs` lines 1 to 30; `crates/rcfd-mcp/tests/build_mesh_annulus_pipe_f1091.rs`
lines 1 to 200 (R6 and the case text `ANNULAR`, line 148); `crates/rcfd-api/tests/exp_rot_pc.rs` lines 300 to 360 (a
swirl inlet by `velocity_expression_x/y/z` on an `annulus_3d_sector`). The periodic tests of `rcfd-fv`, `rcfd-mesh`,
`rcfd-turb` and `rcfd-io` (listed by `git grep -l "set_periodic\|periodic_with\|\$Periodic"` over `crates/*/tests`) call
library code this work does not change; the `rcfd-api` ones (`f296_seam_diffusivity.rs`, `f302_seam_diffusivity.rs`) build
their meshes through generator branches of `build_mesh` that this work does not change.

**The schema golden.** No Rust test compares the flow schema's JSON with a recorded text (ADR 0637 read 5; the tests above
read the live export). The recorded form of the case schema is `apps/studio-web/capabilities/inventory.json`, which lists
every leaf case key as a row `case:<path>` (a `*` for a named entry) with counts, written by `npm run capabilities`
(`apps/studio-web/scripts/write-capabilities.mjs`, read in full; `tests/support/capabilities.ts` lines 1 to 120, the leaf
walk) and held by `tests/unit/capabilities.spec.ts` under `npm test`, with its report `docs/studio-coverage.md` (lines 1
to 60: the counts at lines 26, 28 and 49 and the per-section count of `mesh` at line 51). It was last regenerated at
4d6152bc6 (2026-12-04); since then only `solid_case.rs` changed among the engine's sources, which `settings.schema` does not
export, so it is taken to be current at e772fb1f.

No outside source: the pairing is a rigid rotation or a translation and a nearest-face search, the same as the solver's own
`periodic_map` (geometry.rs lines 219 to 272) and `PeriodicRotation::apply_point` (mesh.rs lines 49 to 100), and the
tests' independent rotation about z is the first-principles map (x, y, z) to (x cos t - y sin t, x sin t + y cos t, z).
No reference value is cited (rule 4).

## Design

**D1. The table** `mesh.periodic_pairs`, appended as the last field of the `mesh` object (after `sliding`), a
`Schema::named` collection made optional (D2), so it is absent from the data, text and hash of every case that does not
write it. Each entry `mesh.periodic_pairs.<name>`:

| Key | Schema | Meaning |
|---|---|---|
| `a` | string, default empty | the patch whose faces are mapped onto `b` |
| `b` | string, default empty | the partner patch |
| `type` | enumeration `rotational` (default), `translational` | the transform |
| `origin` | list of lengths, unit m, default empty (the origin) | a point of the rotation axis (rotational) |
| `axis` | list of numbers, default empty | the rotation axis, any length but zero (rotational; required) |
| `angle` | number, unit deg, default 0 | `b` is `a` rotated by `angle` degrees, right-handed about `axis` through `origin` (rotational; not 0, below 360 in size) |
| `offset` | list of lengths, unit m, default empty | `b` is `a` shifted by `offset` (translational; required, not zero) |
| `tolerance` | length, at least 0, default 0 | the largest mismatch accepted, in m; 0 = the solver's own matching tolerance (D4) |

Coordinates are those after `mesh.scale` and before `[mesh.transform]` (as `mesh.transform.rotate_origin` reads them and as
MT101 leaves the `mesh` settings alone).

**D2. An optional named collection.** `Schema::optional` (`crates/rcfd-core/src/settings.rs`) accepts a `Kind::Named` as
well as a `Kind::Object`; its panic message for any other kind is unchanged. Every code path that honours `optional`
(`coerce`, `get`, `set`, `default_value`, the JSON Schema export's `x-rcfd-optional` and `required`) already reads the flag
without regard to the kind, so a schema without such a collection behaves as before. Without D2 a named field would sit in
the data of every case as `{}`, changing `to_toml` and `to_json_string` of every case (H1 of `case_hashes_w48u.rs`) and the
`required` list of `mesh`, an edit that is not purely additive.

**D3. Settings checks** (`crates/rcfd-api/src/periodic_pairs.rs`, `check`, added to the list of `Case::semantic_errors`
after `mesh_transform::check`, so they refuse at parse): for each entry, at `mesh.periodic_pairs.<name>` or its field:
`mesh.source` is `file` (a generator makes its own pairs: `periodic_x`, `periodic_y`, `periodic_z` or its fixed pairs);
`a` and `b` set and different; no patch in two entries; rotational: `axis` three finite numbers not all zero, `origin`
empty or three finite numbers, `angle` finite, not 0, below 360 in size, `offset` empty; translational: `offset` three
finite numbers not all zero, `axis` and `origin` empty, `angle` 0. `check_raw` (added to `Case::check_json`, as
`mesh_transform::check_raw`) refuses an `angle` given as a string (a unit string would be stored in radians).

**D4. The pairing before the run** (`periodic_pairs::apply(case, mesh)`), called in the file branch of
`build_untransformed_mesh` on the mesh after `mesh.scale`, for a mesh file and a recipe alike. Without the table it returns
its argument unchanged. For each entry in name order, at `mesh.periodic_pairs.<name>` or its field:

1. `a` and `b` are patches of the mesh (else the patch names are listed), neither already periodic (kind `Cyclic`, a
   partner or a rotation; else its partner is named), with equal face counts (else both counts).
2. The transform T: rotational `PeriodicRotation { origin, axis: unit(axis), angle: angle.to_radians() }.apply_point`;
   translational `x + offset`.
3. The mismatch: for each face f of `a`, `d_f` = the smallest `|c_g - T(c_f)|` over the faces g of `b`; for each face g of
   `b`, `e_g` = the smallest `|T(c_f) - c_g|` over the faces f of `a`; the worst mismatch is the largest `d_f` or `e_g`,
   its place the centre `c_f` or `c_g` of that face, with the patch's name and the face's index in the patch.
4. The tolerance: the solver's `tol_s = 1e-6 max(s, V^(1/3))`, `s` the distance between the two patches' mean face centres
   (translational) or 1e-30 (rotational), V the mesh volume, as in `periodic_map`; `tolerance` 0 means `tol_s`; a
   `tolerance` above `tol_s` is refused at `.tolerance` (the solver would refuse such a pair when the run starts).
5. Refused when the worst mismatch exceeds the tolerance, with the message "the faces of '<a>' and '<b>' do not match under
   the transform: worst mismatch <w> m (tolerance <t> m) at (<x>, <y>, <z>), face <i> of '<patch>'", the numbers written by
   Rust's `{:e}` (shortest round-trip); also refused when two faces of `a` have the same nearest face of `b`.
6. Paired: rotational `mesh.set_periodic_rotation(a, b, origin, axis, angle.to_radians())`; translational
   `set_periodic(a, b)` then `set_periodic(b, a)` (the order of `box_2d_graded`).

The angle conversion and the call are the generator's own (`sector_angle.to_radians()`, axis `[0, 0, 1]` made unit by
`set_periodic_rotation`), so a key with the generator's numbers gives the generator's rotation bit for bit. The search is
brute force over face pairs, the cost of `periodic_map`.

**D5. The page.** A section "Periodic pairs of a mesh file" in `docs/case-schema.md` after the mesh transform's, naming
`mesh.periodic_pairs` and `mesh.periodic_pairs.<name>` and its keys in backticks (P1 and P2 of `case_schema_page.rs`), with
no fenced `toml` block (so neither `case_hashes_w48u.rs` nor `rules_w19c.rs` E2 gains a case).

**Edits to existing files (set-up of the code), counted:** seven, in six files: `crates/rcfd-core/src/settings.rs` one
(`optional` and its doc comment); `crates/rcfd-api/src/lib.rs` one line (`pub mod periodic_pairs;`);
`crates/rcfd-api/src/schema.rs` one field; `crates/rcfd-api/src/sim.rs` one (the file branch's return through `apply`);
`crates/rcfd-api/src/case.rs` two lines (`check_raw` in `check_json`, `check` in `semantic_errors`);
`docs/case-schema.md` one section. New files: `crates/rcfd-api/src/periodic_pairs.rs`, the test file
`crates/rcfd-api/tests/periodic_pairs_f1029.rs` (header `ADR 1021`, `F-1029`) and its mutation patch, and
`docs/roadmap/proposals/1021-F-1029.json`. The test's meshes are written by the test into a folder under `TMP`, so no
data file is committed. No golden, hash table, `baseline_hashes.rs`, registry, reader, generator or solver file is edited.

## The registered meshes and cases

- **S**, the sector: `annulus_3d_sector` nx 6, ny 4, nz 3, r_in 0.5, r_out 1.0, lz 0.5, sector_angle 40.0, grading 1.5
  (ADR 1008's R6). G_S its generator mesh (`build_mesh` of the generator case). F_S: G_S with `theta_min` and `theta_max`
  set to kind `Generic`, no partner and no rotation (`Mesh::from_topology` of its edited topology), written by
  `rcfd_io::native_mesh::write_file`; F_S+: G_S written with its pair. K_S: the case with `mesh.source = "file"`,
  `mesh.file` F_S and `[mesh.periodic_pairs.seam]` a `theta_min`, b `theta_max`, rotational, origin [0, 0, 0], axis
  [0, 0, 1], angle 40.0.
- **T**, the channel: `box_2d` nx 8, ny 6, lx 1.0, ly 0.5, periodic_x true. G_T, F_T (`xmin`, `xmax` generic, unpaired)
  and K_T as above with `[mesh.periodic_pairs.x]` a `xmin`, b `xmax`, translational, offset [1.0, 0, 0].
- **Q**, the recipe: `q.recipe.json` (form 1) naming F_S by path and hash with one step, a cell zone `rotor` by cylinder of
  radius 2.0 (every cell); K_Q as K_S with `mesh.file` the recipe. Its reference is G_S with `add_cell_zone("rotor", every
  cell)`.
- **Steady case SW** on S: ADR 1008's `ANNULAR` (nu 0.01, initial (0, 0, 1), `zmax` zero gradient with pressure fixed 0,
  `inner` and `outer` fixed 0, simplec, upwind) with `zmin` fixed by `velocity_expression_x = "-1 [1/s] * y"`,
  `velocity_expression_y = "1 [1/s] * x"`, `velocity_expression_z = "1 [m/s]"` (a solid-body swirl, so the seams carry a
  rotated velocity); 60 iterations (`Simulation::run(60)`), as `baseline_hashes.rs`.
- **Steady case CH** on T: nu 0.1, `physics.body_force` [1, 0, 0], `ymin` and `ymax` fixed 0, simplec, upwind; 60
  iterations.
- **Transient case SWt**: SW with `algorithm = "piso"`, `dt = 0.01`, `end_time = 1.0`; 5 steps (`Simulation::step` five
  times), with `rotational_periodic_implicit` set on `pimple_solver_mut()` before the first step.

The relative difference of two runs, per quantity (ux, uy, uz, p, the face flux): the largest absolute difference divided
by the largest absolute value of the generator run's quantity. Geometry: face centres and cell centres divided by r_out,
area vectors by the largest area, volumes by the largest volume.

## Checks

All in `crates/rcfd-api/tests/periodic_pairs_f1029.rs` unless named otherwise; each test prints its numbers and `met` or
`MISSED` per row before its one assertion. No row is of kind validation: the item claims no agreement with a measured case.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| P1 | a1 | `p1_rotational_pair_on_a_mesh_file`: `build_mesh(K_S)` is a result; `theta_min` and `theta_max` are `Cyclic`, partners, the rotation of each equal in bits to G_S's; `rcfd_io::native_mesh::mesh_differences(M, G_S)` is empty | every item; 0 differences | the acceptance (a1); the tolerance table, row "Bit-identity of default output" | 0 | 1 | code verification |
| P2 | a1 | `p2_translational_pair_on_a_mesh_file`: the same for K_T against G_T (`xmin`, `xmax` `Cyclic`, partners, no rotation) | every item; 0 differences | the acceptance (a1); as P1 | 0 | 1 | code verification |
| P3 | a1 | `p3_rotational_pair_on_a_recipe`: `build_mesh(K_Q)` is a result and `mesh_differences` against G_S with the zone `rotor` is empty | 0 differences | the acceptance (a1, "mesh file or recipe") | 0 | 1 | code verification |
| R1 | a2 | `r1_wrong_angle_is_refused_with_the_worst_mismatch_and_its_place`: K_S with angle 39.0: `build_mesh` and `Simulation::new` refuse with a diagnostic at `mesh.periodic_pairs.seam`; the worst mismatch w in its message equals the test's own w_t (the brute force of D4 step 3 with the rotation written as cos and sin about z) within 1e-12 relative; the place in the message is the centre of a face of `theta_min` or `theta_max` whose own mismatch equals w_t within 1e-12 relative | every item; 1e-12 | the acceptance (a2); the tolerance table, row "Same discrete problem by two routes" (1e-12 where only rounding separates) | w about 1.7e-2 m, differences near 1e-16 | 1e-12 over 1e-16 = 1e4 | code verification |
| R2 | a2 | `r2_wrong_offset_is_refused_with_the_worst_mismatch_and_its_place`: K_T with offset [0.9, 0, 0], as R1 (w_t by the test's own brute force) | as R1 | as R1 | w = 0.1 m | 1e4 | code verification |
| R3 | a1, a2 | `r3_refusals_are_located`: each refused at its path, the message holding the named text: (a) a `theta_lo`, at `.a`, the patch names; (b) the key on the generator case of S, at `mesh.periodic_pairs.seam`, at parse; (c) the key on F_S+, at `.a`, the partner `theta_max`; (d) b `zmin`, at `mesh.periodic_pairs.seam`, both face counts; (e) tolerance 1.0, at `.tolerance`; (f) a equal to b, at `.b`; (g) rotational without axis, at `.axis`; (h) angle 0, at `.angle`; (i) translational with angle 10.0, at `.angle`; (j) angle "40 deg", at `.angle`; (k) `theta_min` in two entries, at the second's `.a` | 11 of 11 | the acceptance (a2); rule 16 | 11 of 11 | 1 | code verification |
| G1 | a3 | `g1_sector_geometry_to_1e_12`: face centres, area vectors, cell centres and volumes of `build_mesh(K_S)` against G_S, relative as above; the count of values whose bits differ printed | each of the four at most 1e-12 | the acceptance (a3) | 0 | unbounded (estimate 0) | code verification |
| S1 | a3 | `s1_steady_laminar_run_on_the_paired_sector_file`: SW on G_S and SW with K_S's mesh section, 60 iterations each: the relative difference of ux, uy, uz, p and the face flux; the iteration counts equal; the FNV-1a hashes printed | each at most 1e-12; counts equal | the tolerance table, row "Same discrete problem by two routes" (1e-12 where only rounding separates) | 0 | unbounded (estimate 0) | code verification |
| S2 | a1 | `s2_steady_laminar_run_on_the_paired_channel_file`: CH on G_T and with K_T's mesh section, as S1 | as S1 | as S1 | 0 | unbounded (estimate 0) | code verification |
| F1 | a4 | `f1_implicit_rotational_mode_on_key_pairs`: SWt with the setting true on G_S and with K_S's mesh section: the relative difference of ux, uy, uz, p and the face flux after 5 steps; control: SWt on K_S's mesh with the setting false differs from true in at least one value | each at most 1e-12; the control differs | as S1; ADR 0664 (the setting acts where a rotational pair exists) | 0; differs | unbounded (estimate 0) | code verification |
| K1 | a5, a6 | `k1_the_json_schema_lists_the_optional_table`: in `case_schema().to_json_schema()`, `mesh.properties.periodic_pairs` has `x-rcfd-optional` true and `x-rcfd-named-objects` true, its entry has exactly the eight keys of D1 with their types, `mesh.required` does not name it and is otherwise the list of the other fields; the data of `Case::new()` and of the generator case of S hold no `periodic_pairs` | every item | the acceptance (a5, a6) | as stated | 1 | unchanged default output |
| K2 | a5 | the schema golden measured on a scratch copy: `git archive` of the head's `apps/studio-web` and `docs` into the scratch folder, `node apps/studio-web/scripts/write-capabilities.mjs` there with `RCFD_BIN` the release `rcfd` of this work, then `git diff --no-index` of the written `inventory.json` and `studio-coverage.md` against the committed ones | `inventory.json`: exactly the 8 rows `case:mesh.periodic_pairs.*.` a, angle, axis, b, offset, origin, tolerance, type added, and the counts `case_key` 951 to 959 and `total` 1386 to 1394; `studio-coverage.md`: only those two counts (lines 26, 28, 49) and the `mesh` count of line 51 raised by 8 | the acceptance (a5); rule 3 (additive golden edit) | as stated | 1 | unchanged default output |
| D1 | a6 | `cargo test -p rcfd-api --release --test case_hashes_w48u`, unedited (H1: settings hash, both texts and mesh hash of every case file and doc block equal to R0) | pass | rule 3; the acceptance (a6) | pass | 1 | unchanged default output |
| D2 | a6 | `cargo test -p rcfd-api --release --test baseline_hashes`, unedited | pass | rule 3 | pass | 1 | unchanged default output |
| D3 | a6 | unedited, named: `rcfd-core` and `rcfd-api` `--lib`; `rcfd-api` `case_schema_page`, `mesh_transform_w48u`, `feature_registry_f1108`, `ui_metadata_adr0730`, `ui_byte_identity_adr0730`, `rules_w19c`, `native_mesh_f1087`, `physics_schema`; `rcfd-mcp` `list_features_f1026`, `build_mesh_annulus_pipe_f1091`; `rcfd-cli` `ui_cli_adr0730` | 0 failed | rule 3; rule 7 | 0 failed | 1 | unchanged default output |
| NC1 | a3 | `nc1_the_comparison_sees_a_different_mesh`: `mesh_differences` and G1's metric of `build_mesh(K_S)` against the generator mesh of S with sector_angle 41.0 | non-empty; G1's metric above 1e-12 | rule 16 (a negative control) | non-empty | 1 | code verification |
| N1 | a6 | `git diff --stat e772fb1f <head before the addendum>` names only this ADR, the six files of D1 to D5, `periodic_pairs.rs`, the test file, its patch and the proposal; the committed patch passes `git apply --check` at that head without its first line | none else; applies | rules 2, 3 and 9; the brief (files owned) | none else; applies | 1 | unchanged default output |

The fixed commits of N1 are this work's base e772fb1f and its own head, never `origin/main` (the brief). R1, R2, R3 and
NC1 are the negative controls. K2 makes no edit on the branch: the golden is the lead's to re-record with the maintainer's
word (rule 3, question 1 below).

**The registered run**, each command once, in the worktree, with
`CARGO_TARGET_DIR=E:\projects\cfd\w49i-work\f1029-periodic-pairs-case-key-scratch\target`, `CARGO_BUILD_JOBS=8` and
`TMP`, `TEMP` the scratch `tmp`, on the commit of the code, the test file and its patch:

0. by rule 7: `cargo fmt -p rcfd-core -p rcfd-api --check`; `cargo clippy -p rcfd-core -p rcfd-api --all-targets -- -D
   warnings`;
1. `cargo test -p rcfd-api --release --test periodic_pairs_f1029 -- --test-threads=1 --nocapture` (P1 to P3, R1 to R3,
   G1, S1, S2, F1, K1, NC1);
2. `cargo test --release --no-fail-fast --lib -p rcfd-core -p rcfd-api`; `cargo test -p rcfd-api --release --no-fail-fast
   --test case_schema_page --test mesh_transform_w48u --test feature_registry_f1108 --test ui_metadata_adr0730 --test
   ui_byte_identity_adr0730 --test rules_w19c --test native_mesh_f1087 --test physics_schema`; `cargo test -p rcfd-mcp
   --release --no-fail-fast --test list_features_f1026 --test build_mesh_annulus_pipe_f1091`; `cargo test -p rcfd-cli
   --release --test ui_cli_adr0730` (D3);
3. `cargo test -p rcfd-api --release --test case_hashes_w48u` (D1); `cargo test -p rcfd-api --release --test
   baseline_hashes` (D2);
4. `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp`, then K2's copy and `node` run in the scratch folder;
5. after the proposal commit: `git diff --stat e772fb1f HEAD` and `git apply --check` of the committed patch without its
   first line (N1); `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check --start
   1145 docs/roadmap/proposals/1021-F-1029.json`; `python scripts/process_report.py --check`.

A command of more than two minutes runs in the background and is waited for. A test that fails on a file refused by the
operating system under the shared machine's load is reported as such, not run again.

## Negative controls and mutations (rule 16)

R1, R2, R3 and NC1 above. Each mutation is applied alone to a `git archive` copy of the head in the scratch folder by an
exact text replacement, compiled first (`cargo build --release -p rcfd-api --tests` with `--target-dir` a scratch
`target/mutation`), then the named test run once; each must fail.

| Id | Mutation | Reach | Must fail |
|---|---|---|---|
| MU1 (committed) | `apply` passes the angle in degrees to `set_periodic_rotation` (the check of step 3 unchanged) | every rotational key pair is stored with a rotation of 40 rad | P1 |
| MU2 | the worst mismatch is the smallest of the `d_f` and `e_g`, not the largest | the refusal's number and place; a mismatched pair whose best face matches passes | R1 |
| MU3 | a translational pair is set one way only (`set_periodic(a, b)` without `set_periodic(b, a)`) | `xmax` stays generic without a partner | P2 |
| MU4 | step 5's comparison is skipped (every pair is accepted) | no mismatch is refused by the key | R1 |
| MU5 | `periodic_pairs` is not made optional in the schema | the data of every case holds `periodic_pairs = {}` and `required` names it | K1 |
| MU6 | `check` does not refuse the key on a generator mesh | R3 (b) passes parse | R3 |
| MU7 | the place reported is the first face of `a`, not the worst | the message's place | R1 |

MU1 is committed as `crates/rcfd-api/tests/periodic_pairs_f1029.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release -p rcfd-api --target-dir target/mutation --test periodic_pairs_f1029
p1_rotational_pair_on_a_mesh_file`.

## Decision rule

**Done** for F-1029 if every check P1 to P3, R1 to R3, G1, S1, S2, F1, K1, K2, D1 to D3, NC1 and N1 holds in its
registered run with no amendment, the defaults are bit-identical and each mutation MU1 to MU7 is caught by a registered
check. **Partial** otherwise. A miss is recorded with its number and its diagnosis, kept as an ignored `*_known_miss`
record with its limit (rule 2). The golden edit of K2 is not made on the branch; it waits for the maintainer's word at the
merge and does not decide the outcome.

## Not covered

Pairs on generator meshes (refused, R3 (b); question 2). F-746 itself (the default or a case key for the implicit mode):
F1 checks the library setting on these pairs. Non-conformal (non-matching) periodic pairs: the solver pairs faces one to
one, so the key does too. Pairs whose faces match only after `[mesh.transform]` (the key reads the mesh before it).
The Studio's unit tests (`npm test`), which hold the golden of K2, are not run (the lead's instruction).

## Open questions for the maintainer

1. **The additive golden edit of K2.** (a) Approve it: the lead regenerates `inventory.json` and `docs/studio-coverage.md`
   with `npm run capabilities` at the merge (recommended: eight added rows, the counts follow from them); (b) leave the
   inventory stale until a later regeneration. Not taken here (rule 3).
2. **The key on generator meshes.** The acceptance names "a mesh file or recipe"; D3 refuses the key on a generator. (a)
   Keep the refusal (recommended: a generator makes its own pairs, and a key could pair a generator's patches twice); (b)
   allow it on generators whose patches are not paired. A question of scope, so it is listed and not taken (rule 6).

## Amendment 1 (2026-12-05): the fmt command of step 0

Written after the registration and before the code's commit and any run of a check. Step 0 of the registered run names
`cargo fmt -p rcfd-core -p rcfd-api --check`. Formatting the new files with `cargo fmt -p rcfd-core -p rcfd-api` (write
mode, before the code's commit) stopped with "The filename or extension is too long. (os error 206)": `cargo fmt` hands
every target file of `rcfd-api` to one `rustfmt` command line, longer than Windows allows, as ADRs 0943, 0989 and 0997
found. The command as registered cannot run on this machine; it is a defect of the set-up, not of the code. Step 0's
format check is `python scripts/fmt_check.py rcfd-core rcfd-api` instead (the repository's batched form of the same
check; its spelling was tried on the untouched crate `rcfd-linalg`, which it reported in one batch with exit 0); the
new and edited Rust files were formatted with `rustfmt --edition 2021` before the code's commit. The clippy command and
every check row P1 to N1, their limits and the decision rule are unchanged.

## Amendment 2 (2026-12-05): the format miss of step 0 and its corrected run

Written after the run of step 0 and before the correction and its run. The format check of step 0
(`python scripts/fmt_check.py rcfd-core rcfd-api`, Amendment 1) ran once at 99523f2fc and missed: exit 1, with one
difference only, in `crates/rcfd-api/src/lib.rs`, where `rustfmt` sorts the line `pub mod periodic_pairs;` after
`pub mod particles;` and the code put it after `pub mod mesh_transform;` (the file was not among those formatted by hand
before the commit). Clippy of step 0 passed (exit 0). The miss stays a miss of the run at 99523f2fc. The correction moves
that one line to the place `rustfmt` gives it and changes nothing else; the corrected run is the same command, once, at
the commit of the correction. Steps 1 to 3 ran at 99523f2fc; the moved line is a module declaration, so the compiled
code is the same and they are not run again.

## Addendum 1: results (2026-12-05)

Registration f9e66d871; Amendment 1 bb450ce80; code 7a86401f7 and the patch 99523f2fc; Amendment 2 e5f5ac78e and its
correction 12f31d2bb. Steps 0 to 4 ran once each, in release, with the target folder of this work: steps 0 to 3 at
99523f2fc, the corrected format check of step 0 at 12f31d2bb, step 4 at 99523f2fc's tree (`git archive`).

| Id | Limit | Measured | Met |
|---|---|---|---|
| P1 | every item; 0 differences | both patches `Cyclic` with each other as partner; rotation bits equal to the generator's (angle 0.6981317007977318 and its negative); `mesh_differences` 0 | met |
| P2 | every item; 0 differences | `xmin`, `xmax` `Cyclic`, partners each other, no rotation; 0 differences | met |
| P3 | 0 differences | 0 against G_S with the zone `rotor` (72 cells) | met |
| R1 | every item; 1e-12 | refused at `mesh.periodic_pairs.seam` by `build_mesh` and `Simulation::new`; worst 1.6132225500962643e-2 m, the test's own the same (relative 0); place (0.924320167148154, 0, 0.25), face 7 of `theta_min`, own mismatch equal (relative 0) | met |
| R2 | as R1 | worst 9.999999999999998e-2 m (relative 0); place (0, 0.0416667, 0.0625), face 0 of `xmin` (relative 0) | met |
| R3 | 11 of 11 | 11 of 11, each at its registered path | met |
| G1 | each at most 1e-12 | 0, 0, 0, 0; 0 values with differing bits | met |
| S1 | each at most 1e-12; counts equal | 60 and 60; ux, uy, uz, p, flux 0; hashes 24e1b2144a5b7a1a both | met |
| S2 | as S1 | 60 and 60; all 0; hashes f8be85d3fe38abd3 both | met |
| F1 | each at most 1e-12; the control differs | all 0 (hash 716c4ffa53cd8eb9 both); control off differs (largest relative 1.073e-2, hash c31d8bd2bf96651d) | met |
| K1 | every item | 7 of 7; `mesh.required` 37 names | met |
| K2 | 8 rows; counts 959 and 1394; coverage lines 26, 28, 49 and `mesh` 105 to 113 | exactly that (diff below) | met |
| D1 | pass | `case_hashes_w48u` 1 passed | met |
| D2 | pass | `baseline_hashes` 3 passed, 1 ignored (as on main) | met |
| D3 | 0 failed | `--lib`: rcfd-api 160 passed (4 ignored), rcfd-core 52 (1 ignored); rcfd-api files 2, 6, 13, 8, 11, 8, 5, 7 passed (ignored as on main); rcfd-mcp 9 and 7 passed; rcfd-cli `ui_cli_adr0730` 6; 0 failed | met |
| NC1 | non-empty; above 1e-12 | 8 differences; largest 2.428e-2 | met |
| N1 | none else; applies | at 12f31d2bb: this ADR, the six files of D1 to D5, `periodic_pairs.rs`, the test file and its patch (the proposal follows in the addendum's commit); `git apply --check` passes | met |
| step 0 | format and clippy clean | clippy exit 0; format exit 1 at 99523f2fc (one line of `lib.rs`), exit 0 at 12f31d2bb after Amendment 2 | missed, then corrected |

K2's diff, the additive golden edit (rule 3) to be made by the lead with the maintainer's word: `inventory.json` gains
the eight rows `case:mesh.periodic_pairs.*.` a (string), angle (number), axis (array), b (string), offset (array), origin
(array), tolerance (number), type (string, enum rotational, translational) after `case:mesh.nz_right`, and its counts
`case_key` 951 to 959 and `total` 1386 to 1394; `docs/studio-coverage.md` changes "Case schema keys" 951 to 959, "All"
1386 to 1394, the heading "Case schema keys (959)" and `mesh` (105) to (113). Nothing is removed or changed otherwise.

Mutations, each alone on a `git archive` copy of 99523f2fc, compiled first, the named test run once:
- MU1 (committed) caught by P1 (rotation 40.0 rad; 2 differences).
- MU2 caught by R1 (worst 9.607e-3 against 1.613e-2).
- MU3 caught by P2 (`xmax` generic).
- MU4 caught by R1 (no refusal).
- MU5 caught by K1 (38 required names; `periodic_pairs` in the data).
- MU6 caught by R3 ((b) not refused).
- MU7 caught by R1 (the place's own mismatch off by 4.045e-1).

7 of 7 caught.

Deviations: the format command (Amendment 1) and its miss and correction (Amendment 2). The mutations were compiled with
`cargo test --release -p rcfd-api --target-dir <scratch>/target/mutation --test periodic_pairs_f1029 --no-run` in place
of `cargo build --release -p rcfd-api --tests`: the same compile of the test that each mutation runs. Not run: none.

Decision by the registered rule: **partial**. Every check holds and 7 of 7 mutations are caught, and the defaults are
bit-identical (D1, D2, D3, K1), but the run has two amendments, both of the format check of step 0.

Size (actual): partial; 0; 0; 2; about 460000.

## Open questions for the maintainer

1. **The additive golden edit of K2** (the registration's question 1). Options: (a) approve it, and the lead
   regenerates the two files at the merge; (b) hold the key back. Recommended: (a); the diff above only adds.
2. **The key on generator meshes** (the registration's question 2). Options: (a) keep the refusal; (b) allow the key to
   add pairs on a generator mesh. Recommended: (a); generators make their own pairs.
3. **The outcome of F-1029.** Every check of the acceptance holds; the item is partial only by the amendments of the
   format command. Options: (a) leave it partial and close it by a registration that runs the checks again unamended
   (rule 13); (b) the lead marks it done on the evidence above. Recommended: (a), as the rule is written.

## For the lead: roadmap entries

> Status of F-1029: partial.

> Note: ADR 1021, 2026-12-05, partial: mesh.periodic_pairs pairs two patches of a mesh file or recipe; every registered check met (geometry and steady runs of the paired annulus sector bit-equal to the generator's, F-746's implicit mode unchanged, refusals with the worst mismatch and its place), 7 of 7 mutations caught; partial only by two amendments of the format check of step 0.

> Gap: a registered run of ADR 1021's checks with no amendment (rule 13); the additive schema golden edit of the eight mesh.periodic_pairs keys waits for the maintainer.

The same entries are in `docs/roadmap/proposals/1021-F-1029.json`.
