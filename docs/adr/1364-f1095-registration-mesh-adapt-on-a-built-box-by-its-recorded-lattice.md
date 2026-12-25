# ADR 1364: F-1095 registration: [mesh.adapt] on a built cavity_2d, box_2d or box_3d mesh by its recorded lattice

Status: **REGISTERED 2026-12-22, written before any code of F-1095 and before any run of its checks.** Files were read; nothing was compiled or run.
Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1095-adapt-built-lattice.md` ([the brief](briefs/f1095-adapt-built-lattice.md)) and under
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1095-adapt-built-lattice`; the base B is d05b59a84, the tip of F-1094 ([ADR 1361](1361-f1094-registration-build-recipe-of-box-3d-and-layering-on-a-built-box.md)).
Scratch folder `E:/projects/cfd/w49i-work/f1095-scratch`, with one target folder for this source tree and one for a scratch copy.

Size (agent): done; 0; 0; 1; 250000

## Acceptance, in clauses

From `docs/roadmap.json`, F-1095, and the lead's words:

- **a1** A built mesh of the three families records its lattice (axis coordinates and side patches) as a provided structure.
- **a2** `[mesh.adapt]` accepts a mesh file that provides a lattice and builds its base lattice from it instead of from `mesh.generator`. The lead: the lattice is rebuilt from the recipe and compared, never believed; a record that does not fit is refused by name.
- **a3** Any other mesh file is refused with a located message naming the missing structure.
- **a4** `cases/cavity/adapt_re100.toml` on its built mesh gives the generator run's cycle records and field bits. The lead: equality bit for bit over at least two adaptation events.
- **a5** Generator cases keep their results and refusal texts.
- **a6** Defaults keep their bits; `baseline_hashes.rs` and the case and mesh hash tables pass unedited.
- **a7** (the lead) Say what happens to the recorded lattice and layer stack after an adaptation or a layering event is written out.

## What the code says

- `base_lattice` (`sim/adapt.rs`) makes the `AmrMesh` from the generator's keys: uniform axis coordinates, the refined axes, six side patches and `mesh.adapt.max_level`. `check` refuses a mesh file, other generators, and a graded, layered, periodic, sectioned or rotated box.
- `base_lattice` runs twice in a run: when the simulation is made and at its first step, which is the whole loop. The preview (`mesh.preview`) uses the same two entries.
- The native file has a place for a lattice since F-1087, `provided/lattice`: the arguments of `AmrMesh::new`. Nothing writes it; `inspect_mesh` shows it.
- The lattice's own mesh has the generator's points and patches but its own order of cells and faces (ADR 0262 D2), so its content hash is not the file's. Comparing the file with the lattice's mesh is therefore no bit test.
- The registry's condition `am_file` refuses every mesh file on the settings alone.
- The only writers of native mesh files are `build_mesh` and `refine_case_mesh`, both from a recipe. A run writes its fields, the mesh they live on and its reports in other formats; it never writes a `.rcfdmesh` file.

## Design

- **D1, the record.** `build_mesh` writes `provided/lattice` for `cavity_2d`, for a `box_2d` that is uniform and has neither wall layers nor a periodic side, and for a `box_3d` of section `box`: the boxes that the generator path adapts. The record is the base lattice of the recipe with `max_level` 0,
  because how far a run refines is the case's `mesh.adapt.max_level` and no property of the mesh. Other builds get no section. The reply and `inspect_mesh` give it under `provided.lattice`, in the form `inspect_mesh` has had since ADR 1003.
- **D2, one function.** The generator path's coordinates, axes and patches come from one function of a generator case; `base_lattice`, the record and the comparison use it. The generator path calls it with the same arguments in the same order as today.
- **D3, not believed.** For a mesh file the lattice is the one of the recorded recipe (`built::of`, ADR 1343 D1). The file's section must equal the record made from the recipe in every field: coordinates by their bits, axes, `max_level`, patch names and kinds. That is a static check.
  Then the case's mesh, as the run reads it (scale, pairs and transform included), must be the mesh the recipe builds, by `native_mesh::mesh_differences`. `base_lattice` makes that comparison each time it is called, so a file changed between the start and the first step is found too.
- **D4, the messages.** At `mesh.source`: `a mesh file is not available with [mesh.adapt] unless it provides its base lattice: ` and what is wrong with this one: the name of the missing section, the missing recipe, the differing field, or the first difference of the meshes.
  The start of today's text is kept, because existing tests look for it. A case with `mesh.source = "file"` and no file name keeps today's whole text.
- **D5, the registry.** `am_file` fires on a mesh file only where `mesh.file` is empty; what a file holds is no setting, and `adapt.rs::check` decides it (as ADR 1361 D6). The catalogue's sentence and the table's schema doc name the built box.
- **D6, old files.** A `cavity_2d` or `box_2d` file built before this item has no lattice. `build_mesh` with `verify` compares such a file with the rebuilt bytes without the section, so it stays equal; `[mesh.adapt]` refuses it by the section's name, and building it again under another name gives the record.
- **D7, after an event (a7).** The record describes the mesh in its file and nothing else. An adaptation or a layering event changes the mesh in memory only: the mesh file keeps its bytes, and what the run writes (field store, exports) carries the new mesh without any provided structure, so nothing says "lattice" or "layer stack" of a mesh that no longer has that one.
  If such a mesh is put into a native file beside the old records, both features refuse it, because the recipe does not build it. `refine_case_mesh` builds a new file from a changed recipe, whose records are its own.

No new numerical method, so no published source is needed (rule 4); no vendor document was read.

## Set-ups

Meshes: **K1** cavity_2d {nx 8, ny 5, lx 2}; **K2** box_2d {nx 16, ny 4, lx 2, ly 0.5}; **K3** box_3d {nx 4, ny 3, nz 5, lx 1, ly 0.75, lz 1.25}; **N1 to N5**, without a lattice: box_2d with `grading` 2, box_2d with 3 `wall_layers` of `first_layer_height` 0.01, box_2d with `periodic_y`, box_3d with section rectangles, channel_2d.

Adaptive cases, each on the generator and on the built file, all with 2 adaptation steps at least:

- **A1** `cases/cavity/adapt_re100.toml` (24 x 24, cycles 2).
- **A2** ADR 0262's T-S: the 8 x 8 cavity with an empty table (cycles 2).
- **A3** its T-C, the 16 x 4 `box_2d` channel by `simple`, with cycles 2.
- **A4** its T-3, the 4 x 4 x 4 `box_3d` cube, with cycles 2, `max_level` 2, 20 iterations per solve.
- **A5** A2 with `marking = "target_count"`, 300 cells, `indicator = "edge_length"`.
- **A6** A2 with the register of ADR 0262's T-RC, `register_use = "confine"`, and cycles 3.

## Checks

T is `crates/rcfd-mcp/tests/adapt_built_lattice_f1095.rs`. "Bit" is the row "Bit-identity of default output" of the [tolerance table](../process/tolerances.md).

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| B1 | a1 | K1 to K3: `provided/lattice` against coordinates, axes, level and patches written in the test, the reply and `inspect_mesh`; N1 to N5 have no section and null | as stated, 8 of 8 | the acceptance (a1) | as stated | 1 | code verification |
| B2 | a1 | K1 to K3: the mesh of `AmrMesh::new` of the record against the generator's: the set of point bits, the cell count, each patch's kind and face count | equal, 3 of 3 | ADR 0262 D2 | equal | 1 | code verification |
| B3 | a1, a6 | `verify`: K1 to K3 equal; K1 without its section equal (D6); K1 with one coordinate changed by one bit unequal | as stated, 5 of 5 | ADR 0988 D8; D6 | as stated | 1 | code verification |
| E1 | a4 | K1 to K3 and the meshes of A1 to A6: the file read back against the generator's mesh by `mesh_differences`, which includes the derived geometry | no difference, 9 of 9 | ADR 0942 E1, E2; Bit | equal | 1 | code verification |
| E2 | a4 | A1 to A6 run on the file and on the generator: every cycle record, the levels of the final lattice, the final mesh by `mesh_differences`, the bits of `u`, `p` and the face flux, the stop reason; and each run made at least two adaptations that raised the cell count | equal, 6 of 6 | the acceptance (a4); Bit | equal | 1 | code verification |
| P1 | a2 | A2: the preview's meshes `run_mesh` and `adapted_mesh`, file against generator | equal, 2 of 2 | ADR 0377; Bit | equal | 1 | code verification |
| L1 | a3 | no lattice to use: K1 without the section, K1 without its recipe, N1, N4, N5 as built, a Gmsh file; `dynmesh::check` (which holds these checks) and `Simulation::new` | refused at `mesh.source` by both, naming what is missing, 6 of 6 | the acceptance (a3) | as stated | 1 | code verification |
| L2 | a2 | planted in K1's file, the mesh untouched: one coordinate one bit larger; the third axis refined; `max_level` 2; the patch `lid` renamed; `frontAndBack` as wall; the lattice of a 9 x 5 cavity; a recipe with `nx` 9 and its count | refused at `mesh.source` by both, naming the field, 7 of 7; the untouched file is taken | the lead's words (a2) | as stated | 1 | code verification |
| L3 | a2 | record and recipe fit each other but not the mesh: K2 with the mesh of a box one bit longer; `ymin` renamed; `mesh.scale` 2; `mesh.periodic_pairs` on ymin and ymax | refused at `mesh.source` by `Simulation::new`, 4 of 4 | the lead's words (a2) | as stated | 1 | code verification |
| G1 | a5 | generator path: `channel_2d`; `box_2d` with `grading` 2; `box_3d` with section rectangles; and `mesh.source = "file"` without a name | the texts of B, written out in the test, 4 of 4 | the acceptance (a5) | equal | 1 | unchanged default output |
| V1 | a2, a3 | `validate_case` of A2 on its file; the same on a file without the section | no error; an error at `mesh.source` naming the section | D5 | as stated | 1 | code verification |
| W1 | a7 | A2: the bytes of the mesh file before and after the run; the final mesh put into the file beside its records | unchanged; refused at `mesh.source` | D7 | as stated | 1 | code verification |
| W2 | a7 | ADR 1361's P1 (the compressible piston on a built box) stopped when its stack has fewer layers than at the start: the bytes of the file; the mesh of that moment put into the file beside its records | unchanged; refused at `mesh.source` | D7 | as stated | 1 | code verification |
| R1 | a1 | `refine_case_mesh` of A2 on its file: the new file's lattice is that of the 16 x 16 cavity, and the new case starts | as stated | ADR 1343 D2; D7 | as stated | 1 | code verification |
| D1 | a5, a6 | `rcfd-api`: `baseline_hashes`, `case_hashes_w48u`, `adapt_case_f342`, `adapt_preview_f475`, `adapt_store_f476`, `mesh_preview_adr0732`, `native_mesh_f1087`, `feature_registry_f1109`, `feature_registry_f1111`, `case_schema_page`, `ui_byte_identity_adr0730`, `ui_metadata_adr0730`; `rcfd-cli`: `adapt_case_f342` | 0 failed, files unedited | the acceptance (a5, a6); rule 3 | 0 | 1 | unchanged default output |
| D2 | a6 | `rcfd-mcp`: `build_mesh_f1088`, `build_mesh_same_transform_f1088`, `build_mesh_2d_blocks_f1090`, `build_mesh_box_3d_f1094`, `refine_built_mesh_f1099`, `inspect_mesh_recipe_f1089`, `inspect_mesh_families_f1158`, `list_features_f1075` | 0 failed but for the four tests named under "Existing tests" (and K0 of F-1094's open edit), until the edits are approved | the acceptance (a6); rule 3 | as stated | 1 | unchanged default output |

**The registered run**: T once with `--nocapture`, then D1 and D2 once each, release profile, `CARGO_BUILD_JOBS=2` in every shell, at most two test threads, on the commit that holds code and test, after the lead's build word. If A1 alone takes more than two minutes, its part of E2 becomes a heavy record after the run (rule 10's limit for a new test) and A2 to A6 stay.
Beside it: `rustfmt --check`, clippy of the changed crates with `-D warnings`, `git apply --check` of every `*.mutation.patch`, `docs_site`, the proposal check and `process_report.py --check`. A compile error of T is mended before its run; that is not a run.

## Negative controls and mutations

N1 to N5, L1 to L3 and the unequal file of B3 are the controls. E2's two paths share the loop, so it cannot see a fault of `rcfd_fv::adaptive`; ADR 0262 checks that against library runs, and D1 runs them. Mutations, each on a scratch copy, run once against T:

| Id | Mutation | Caught by |
|---|---|---|
| MU1 (committed) | the file's section is not compared with the recipe's record | L2 |
| MU2 | the case's mesh is not compared with the recipe's | L3, W1 |
| MU3 | the record names `lid` as `xmin`'s patch | B1 |
| MU4 | on a file the lattice takes `max_level` 1 instead of the case's | E2 |
| MU5 | `am_file` as at B | V1 |

## Existing tests

The acceptance contradicts what four existing tests assert, that a built cavity has no lattice. They are not edited here; the text needed, for the lead:

1. `crates/rcfd-mcp/tests/build_mesh_f1088.rs`, C2 (line 178): `nm.provided.lattice.is_none()` becomes `nm.provided.lattice.is_some()`.
2. The same file, C4 (line 257): `"lattice": null` becomes the lattice of the 8 x 5 cavity in the reply's form; the exact text is given with the code, when the reply is written.
3. `crates/rcfd-mcp/tests/inspect_mesh_recipe_f1089.rs`, C1 (lines 265 and 268), all of whose builds are cavities: `pv["lattice"].is_null()` becomes `!pv["lattice"].is_null()`, and `nm.provided.lattice.is_none()` becomes `nm.provided.lattice.is_some()`.
4. `crates/rcfd-mcp/tests/inspect_mesh_families_f1158.rs`, F1 (lines 296 and 299), one edit together with ADR 1361's: `pv["lattice"].is_null()` becomes `pv["lattice"].is_null() == (family != "cavity_2d")`, and `nm.provided.lattice.is_none()` becomes `nm.provided.lattice.is_none() == (family != "cavity_2d")`. Its only `box_2d` is periodic and ADR 1361's `box_3d` has section rectangles, so neither has a lattice.

`build_mesh_f1088.rs` C9b and `build_mesh_2d_blocks_f1090.rs` E3 skip adaptive cases on a file while they are refused. They now run and compare `adapt_re100.toml`; that asserts more and needs no edit.

## Decision rule

**Done** if every row is met in its one run, every mutation is caught and the edits above are approved and made; **partial** if a row is missed with its cause known, or the edits are open; **todo** otherwise.

## Not covered

- A graded, layered, periodic or sectioned box, and any mesh without a recipe: refused, as on the generator path. A lattice could describe a graded box, but the generator path does not adapt one.
- Several-step recipes, and a lattice without a recipe: refused, since nothing could be compared.
- Writing an adapted mesh as a native file, or restarting from one: neither exists on the generator path.
- The translator of legacy cases, which does not exist yet.

## Open questions for the maintainer

1. **The edits of three existing test files above.** (a) Approve them as written (recommended: each asserts the absence of what the acceptance asks for). (b) Leave the four tests failing; the item stays partial.

## Amendment 1 (2026-12-22, before any compilation and any run): the exact text of C4

"Existing tests", item 2, left the text open until the reply was written. In `build_mesh_f1088.rs`, C4 (line 257), `"lattice": null` becomes

```text
"lattice": {"cells": [8, 5, 1], "axes": [true, true, false], "max_level": 0, "patches": [
    {"name": "walls", "kind": "wall"}, {"name": "walls", "kind": "wall"}, {"name": "walls", "kind": "wall"},
    {"name": "lid", "kind": "wall"}, {"name": "frontAndBack", "kind": "empty"}, {"name": "frontAndBack", "kind": "empty"}
]}
```

No row and no limit changes.

## Amendment 2 (2026-12-22, before any compilation and any run): a box built before this item loses nothing

The lead's addition: "a cavity built before this item loses nothing it could do. Show that such an old file (written by the code of d05b59a84) still runs, verifies and inspects as before, and that the refusal of adaptation on it says how to rebuild it."

**D8, the refusal of an old file.** Where the file has no section but its recipe builds a mesh with a lattice, the refusal goes on: `because it was built before build_mesh recorded the lattice; build it again under another name with build_mesh {"family":...,"params":{...}} and give the new file as mesh.file`, with the recipe's family and the parameters that were given.
Every other file without the section keeps D4's text.

**The old files.** `crates/rcfd-mcp/tests/old_built_box_f1095.rs` (T2) compiles on d05b59a84 too. After the build word it is copied into a `git archive` of d05b59a84 with a target folder of its own, and its ignored test `write_the_old_files` is run there once with `F1095_OLD_OUT` set.
It writes, for the boxes K1 to K3, the mesh file and its recipe, and in `facts.json` what that code says of them: the reply of `verify`, the whole reply of `inspect_mesh`, and the hashes of `u`, `p` and the face flux after 20 iterations of a lid-driven flow. It does all of it twice in different folders and stops if the facts differ.
The files are committed under `crates/rcfd-mcp/tests/data/old_built_box_f1095/` before the registered run and not written again. Preparing them is no run of a check. The two other boxes are added because they stand in the same place as the cavity.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| O1 | a6 | K1 to K3 as d05b59a84 wrote them: no lattice in the file; `verify` equal; every value recorded from `verify` (but the running package version), `inspect_mesh` and the run is the same now; the run's bits are the generator's | as stated, 3 of 3 | the lead's words; Bit | equal | 1 | unchanged default output |
| O2 | a3 | the same with `[mesh.adapt]`: refused at `mesh.source`, naming the section and the `build_mesh` call; that call, sent as it stands with a name, gives a file of the same mesh, which adaptation takes | as stated, 3 of 3 | the lead's words; D8 | as stated | 1 | code verification |

On another platform than 64-bit Windows, O1 compares the run with the generator's only, because the bits of a run belong to the platform. A key that a later item adds to a reply is no difference; a recorded value that changes is one.

| Id | Mutation | Caught by |
|---|---|---|
| MU6 (committed) | `verify` compares an old file with the rebuilt bytes that hold the lattice | O1 (and B3) |

T2 belongs to the registered run, after T. No other row and no limit changes.

**The proof of the edits**, in a scratch copy, in this order, because the maintainer may answer the first before the second: F-1094's edit of `inspect_mesh_families_f1158.rs` alone, on d05b59a84, where that file must pass; then both items' edits on this branch, where the three files must pass.

## Addendum 1 (2026-12-22): results

The old files were written once by the code of d05b59a84 (a `git archive` with its own target folder) and committed in 4af0c8f5e, 81 kB, before the run. Registered run on 4af0c8f5e: release, `CARGO_BUILD_JOBS=2`, at most two test threads, the target folder of this worktree alone; it compiled without a warning at the first attempt.

| Id | Limit | Measured | Met |
|---|---|---|---|
| B1 | 8 of 8 | 8 of 8 | yes |
| B2 | equal, 3 of 3 | equal, 3 of 3 | yes |
| B3 | 5 of 5 | 5 of 5 | yes |
| E1 | no difference, 9 of 9 | no difference, 9 of 9 | yes |
| E2 | equal, 6 of 6, at least 2 adaptations | equal, 6 of 6; cells 576, 1269, 2799 in A1; 64 to 316, 313, 484, 301 and 328 in A2 to A6; 2 adaptations each, 3 in A6 | yes |
| P1 | equal, 2 of 2 | equal, 2 of 2 | yes |
| L1 | 6 of 6 | 6 of 6 | yes |
| L2 | 7 of 7, the untouched file taken | 7 of 7, taken | yes |
| L3 | 4 of 4 | 4 of 4 | yes |
| G1 | 4 of 4 | 4 of 4 | yes |
| V1 | as stated | as stated | yes |
| W1 | unchanged; refused | unchanged; the mesh of 316 cells refused | yes |
| W2 | unchanged; refused | unchanged; the mesh of 9 layers refused | yes |
| R1 | as stated | the lattice of 16 x 16; the case starts with 256 cells | yes |
| O1 | 3 of 3 | 3 of 3, no recorded value changed, the generator's bits | yes |
| O2 | 3 of 3 | 3 of 3 | yes |
| D1 | 0 failed, files unedited | 13 programs, 0 failed | yes |
| D2 | 0 failed but for the four named tests and K0 | the four and K0 failed, **and `dc_cavity_2d_writes_the_bytes_it_wrote` of `build_mesh_2d_blocks_f1090.rs`** | **no** |

A1 took 3.8 s, so it stays an ordinary test.

**The missed row.** DC builds the 8 x 5 cavity and compares the file with bytes that it puts together without a lattice. It fails for the cause of the four named tests: the acceptance asks for a record in that file. The list under "Existing tests" was incomplete, because only assertions that name the lattice were searched for.
The code is not at fault, but the row said "nothing else" and is missed; its limit is not changed. The recipe's bytes, which DC also compares, are equal. To see whether more was overlooked, 19 further test programs that build meshes or read their files were run beside it (9 of `rcfd-mcp`, 3 of `rcfd-workspace`, 7 of `rcfd-api`): 0 failed.

**The fifth edit**, in `crates/rcfd-mcp/tests/build_mesh_2d_blocks_f1090.rs`: `Lattice`, `axis_coords`, `Grading` and `PatchKind` are imported (three `use` lines), and DC expects the file with the lattice, every value written out. The lines that are new or changed:

```rust
use rcfd_io::native_mesh::{self, Lattice, NativeMesh, Provided};
use rcfd_mesh::gen::{axis_coords, Grading};
use rcfd_mesh::{Mesh, PatchKind};
    // ADR 1364 D1: a built cavity records its base lattice
    let sides = ["walls", "walls", "walls", "lid", "frontAndBack", "frontAndBack"];
    let lattice = Lattice {
        coords: [(8, 2.0), (5, 1.0), (1, 0.25)].map(|(n, l)| axis_coords(n, l, Grading::Uniform).unwrap()),
        axes: [true, true, false],
        max_level: 0,
        patches: sides.map(|s| {
            let empty = s == "frontAndBack";
            (s.to_string(), if empty { PatchKind::Empty } else { PatchKind::Wall })
        }),
    };
            lattice: Some(lattice),
```

**Mutations**, on a scratch copy with its own target folder; each log names `rcfd-api` and `rcfd-workspace` as compiled there: MU1 by L2 (0 of 7); MU2 by L3 (0 of 4) and W1; MU3 by B1 (5 of 8), and by B2 and R1; MU4 by E2 (0 of 6), and by P1; MU5 by V1; MU6 by O1 (0 of 3) and B3 (4 of 5). 6 of 6 caught, each by the rows named before the run.

**The proof of the edits**, in the registered order: F-1094's edit of `inspect_mesh_families_f1158.rs` alone, on d05b59a84: 9 passed, 0 failed. Then all edits of both items with the fifth, on this branch's code: `build_mesh_f1088` 9, `build_mesh_2d_blocks_f1090` 9, `inspect_mesh_recipe_f1089` 8, `inspect_mesh_families_f1158` 9 passed, 0 failed; T and T2 pass there too. The files of this branch are unedited.

**Beside it**: clippy of `rcfd-io`, `rcfd-api`, `rcfd-workspace` and `rcfd-mcp`, all targets, `-D warnings`: clean after two needless borrows in T2 were removed (after the runs; T2 then passed again); `rcfd-api --lib` 169 passed, `rcfd-io --lib` 40 passed; `docs_site` 2 of 2; `rustfmt --check` clean; every `*.mutation.patch` applies.

**Deviations**: the two borrows; the proof of the edits holds one file more than registered.

**Not run**: the hosted full gate.

Actual size: partial; 0 further registrations; 0 heavy runs; 1 question for the maintainer; the bytes read were not measured.

**Decision by the rule: partial.** D2 is missed with its cause known, and the edits are open. With the edits approved and made as proven, the item is done.

**The question for the maintainer** (question 1, with the fifth edit): (a) approve the edits of the four test files as written (recommended: each asserts that a built cavity has no lattice, which the acceptance contradicts); (b) leave the tests failing, and the item stays partial.

### For the lead: roadmap entries

Proposed status: partial (done once the edits are approved and made).

> ADR 1364, 2026-12-22, partial: build_mesh records the base lattice of cavity_2d, of a uniform box_2d and of box_3d with section = box in the mesh file (provided/lattice); [mesh.adapt] takes such a file when the lattice rebuilt from the recipe equals the record and gives the case's mesh bit for bit, and refuses any other file at mesh.source, naming what is missing or wrong (6 of 6 without it, 7 of 7 planted, 4 of 4 changed meshes); six adaptive cases, cases/cavity/adapt_re100.toml among them, give the generator path's cycle records, lattices and field bits; files written by the code before the item still verify, inspect and run as before, and their refusal gives the build_mesh call that rebuilds them; 6 of 6 mutations caught. Open: the maintainer's word on edits of four existing test files that assert that a built cavity has no lattice (build_mesh_f1088.rs, inspect_mesh_recipe_f1089.rs, inspect_mesh_families_f1158.rs and build_mesh_2d_blocks_f1090.rs, the last found only by the run, so row D2 is missed), proven in a scratch copy; with them the item is done.

## Note (2026-12-23): the approved edit is in

Approved by the maintainer's answer of 2026-12-23, item 26, and applied in ac57d8ff0: the edits of the four test files, which pass. With the edit on the branch the decision rule gives **done**; D2 stays recorded as missed in its registered run, with its cause known.
