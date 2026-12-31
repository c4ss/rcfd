# ADR 1640: F-1535 record: three mesh builders that no program used are deleted

Status: **ACCEPTED 2026-12-27.** The maintainer was asked that day whether the builders `radial_impeller`, `stacked_blade` and `valve_axisym` may be
deleted "with their three test files and mutation patches", as one of three questions. The answer: "yes to all three, make those changes". It is the first step
of F-1522, the plan for removing the mesh builders in ADR 1626. There is no brief file: the lead gave the task as a message.

## What is deleted

| File | What it was | Record |
|---|---|---|
| `crates/rcfd-mesh/src/radial_impeller.rs` | one passage of a bladed rotor from tables | [ADR 1158](1158-f1193-registration-lscc-impeller-passage-mesh.md) |
| `crates/rcfd-mesh/src/stacked_blade.rs` | those tables from plane blade sections | [ADR 1230](1230-f133-registration-rotor37-passage-mesh.md) |
| `crates/rcfd-mesh/src/valve_axisym.rs` | a sector of a poppet valve in a pipe and cylinder | [ADR 1223](1223-engine-e3-registration-axisymmetric-valve-mesh.md) |
| `crates/rcfd-fv/tests/f1193_lscc_passage_mesh.rs`, `f133_rotor37_passage_mesh.rs`, `crates/rcfd-mesh/tests/valve_axisym_e3.rs` | their 21 tests | the same three |
| the `.mutation.patch` beside each of the three tests | | |

Also their three `pub mod` lines in `crates/rcfd-mesh/src/lib.rs`. No case key, command, tool, golden, hash table or other test named them, and nothing else changes.
The published tables in `validation-data/reference` and the tests that check them (`f126_lscc_reference.rs`, `f133_rotor37_reference.rs`) stay.

## Which proof is lost, and what brings it back

The three records keep their numbers and are not edited. They repeat from commit `346f807b8`, the last main before this change.

| Lost | It had shown | What brings it back on a free mesh (keys of ADR 1626) |
|---|---|---|
| NASA low-speed centrifugal compressor, passage with tip gap and vaneless diffuser | blade nodes on the tables to 1.1e-16 m, matching periodic sides, 78.4 degrees | N1 mesh from a surface, N4 layers at sharp edges and in thin gaps, N5 matching rotational faces |
| NASA Rotor 37, passage with 0.356 mm gap | published points within 0.12 mm; 83.0 degrees missed the 70 asked for | the same three |
| Valve in a pipe and cylinder (engine step E3) | volume, seat and periodic sides at several lifts; no flow was run on it | N1 and N3 wall layers on any surface; until then an imported mesh |

N1, N3, N4 and N5 bring back a mesher, not these meshes: each case also needs a blade or valve surface made from the published numbers, and its own check. No
item for that exists yet. F-126 needs the first one for its compressor run.

## Checks

| Check | Result |
|---|---|
| Any other file that names the three modules, their functions or their tests | none but ADRs, briefs, the ledger, the roadmap's old notes, two pages of `wiki/sources` and the proposal of F-1193, which are records |
| `cargo check --tests` of `rcfd-mesh` and the twelve crates that depend on it | no error, no warning |
| Every other committed mutation patch, against this tree | all apply |
| Tests | none run here; the pull request's checks run on GitHub |

For the lead: roadmap entries.

> F-1535: ADR 1640, 2026-12-27, done: the builders radial_impeller, stacked_blade and valve_axisym, which no program used, are deleted with their 21 tests on the maintainer's word; their records repeat from commit 346f807b8.

> F-1193, proposed partial: ADR 1640, 2026-12-27, partial: the passage builder and its test are deleted with the mesh builders; ADR 1158 repeats from commit 346f807b8.

> F-133, stays partial: ADR 1640, 2026-12-27, partial: the builder of the Rotor 37 passage and its test are deleted with the mesh builders; ADR 1230 repeats from commit 346f807b8.

> F-126, stays partial: ADR 1640, 2026-12-27, partial: the passage mesh of the compressor case is deleted with its builder, so the run needs a mesh from a surface or a file.

> Engine step E3 (ADR 1223; not yet an item on main): its builder is deleted; valve flow (E4) starts from an imported or free mesh.
