# ADR 1344: F-1285 registration: the coarse pre-solve for pipe_sweep, on the generator path and on a built pipe

Status: **REGISTERED 2026-12-22, written before any code of F-1285 and before any run of its checks.** Files were read; nothing was compiled or run.
Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1285-coarse-pipe-sweep.md` and under
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1285-coarse-pipe-sweep` at d5a353564 (the base B, the tip of F-1099's code, itself not compiled yet), scratch folder
`E:/projects/cfd/w49i-work/f1285-scratch`.

Size (agent): done; 0; 0; 1; 80000

## Why

[ADR 1343](1343-f1099-registration-refine-coarse-pre-solve-and-cell-estimates-from-the-build-recipe.md) asks that the coarse pre-solve of a built pipe gives the generator path's bits. The generator path refuses `initial.method = "coarse"` for `pipe_sweep`, so there are none.
The lead decided on 2026-12-22 (the lead, not the maintainer) that an equal refusal does not meet that clause and that the method for the pipe is this item.

## Proposed entry

- **Title**: The coarse pre-solve (initial.method = coarse) for pipe_sweep, on the generator path and on a built pipe
- **Deps**: F-1099
- **Acceptance**, in clauses:
  - **c1** `initial.method = "coarse"` with `pipe_sweep` divides `mesh.nx`, `mesh.ny` and `mesh.nz` by `initial.coarse_factor`, as for the other families, and starts the run from the interpolated solution on that mesh; a count that the factor does not divide into at least 2 is refused at `initial.coarse_factor`.
  - **c2** On a periodic and an open pipe, a mesh built by `build_mesh` gives the generator path's bits at the start and after iterations.
  - **c3** Every other case keeps its bits and its texts; `baseline_hashes.rs` and the case hash tables pass unedited.

## What the code says

- `init.rs`: `COARSENABLE` names the nine families the method takes, for generator and built cases. `divided` divides `mesh.nx` and `mesh.ny`, `mesh.nz` for names that start with `annulus_3d`, and the `_right` counts of the interface families.
- The three counts of `pipe_sweep` (`crates/rcfd-mesh/src/sweep.rs`, `disc_base` and `pipe_mesh`): `nx` cells across the core, `ny` ring cells, `nz` layers, `(nx^2 + 4 nx ny) nz` cells. All three divided by f give a pipe of the same radius, length and
  core with 1/f^3 of the cells. The grading ratio is that of the whole ring and stays.
- The transfer is `rcfd_post::interpolate` (nearest cell centre with a least-squares gradient). It asks nothing of the topology. Across a periodic pair the gradient has no neighbour on the other side, which only makes the start less good.
- F-1099's built path divides with the same function, so it follows without code of its own.

## Design

- **D1** `pipe_sweep` is added to `COARSENABLE`, and `divided` takes `mesh.nz` for it.
- **D2** The list of families in `docs/case-schema.md` under `initial.method` gets `pipe_sweep`. No case key, schema text, tool description or golden changes.

Nothing here is a new numerical method; no published source is needed and no vendor document was read.

## Set-ups

Each as a generator case and as the same case on the file `build_mesh` wrote; steady SIMPLEC, upwind, `nu` 0.1, radius 0.5, length 1, 20 coarse iterations, 5 fine iterations.

- **P1**, periodic: {nx 4, ny 4, nz 4, core_fraction 0.4, grading 1.5, periodic_z}, body force (0, 0, 1), start at rest, factor 2.
- **P2**, open: {nx 4, ny 4, nz 6}, inlet velocity (0, 0, 1) at `zmin`, fixed pressure at `zmax`, factor 2.
- **P3**, open as P2: {nx 6, ny 6, nz 6}, factor 3.
- **The transfer by hand**: a generator case with the counts written out in the test (P1: 2, 2, 2; P2: 2, 2, 3; P3: 2, 2, 2) and `initial.method = "uniform"`, run for 20 iterations, its velocity and pressure interpolated to the fine mesh by `rcfd_post::interpolate` in the test.

## Checks

T is `crates/rcfd-mcp/tests/coarse_pipe_sweep_f1285.rs`. "Bit" is the row "Bit-identity of default output" of the [tolerance table](../process/tolerances.md).

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| A1 | c2 | P1 to P3: hash of the bits of ux, uy, uz, p and the flux, at the start and after 5 iterations, file against generator | equal, 3 of 3 | the acceptance (c2); Bit | equal | 1 | code verification |
| A2 | c1 | P1 to P3 on the generator path: `init::coarse_case` gives the counts written out in the test and changes no other key than `initial.method` and `solver.max_iterations`; the mesh of that case has 1/f^3 of the cells | as stated, 3 of 3 | the acceptance (c1); the cell count above | as stated | 1 | code verification |
| A3 | c1 | P1 to P3 on the generator path: ux, uy, uz and p at the start against the transfer by hand | 0 differing bits, 3 of 3 | the acceptance (c1); Bit | 0 | 1 | code verification |
| A4 | c1 | refusals, both paths: {5, 3, 4} factor 2 at `mesh.nx` and `mesh.ny`; {4, 4, 3} factor 2 at `mesh.nz`; {2, 4, 4} factor 2 at `mesh.nx` (one cell left): the texts written out in the test, all at `initial.coarse_factor` | equal texts, 6 of 6 | the acceptance (c1); the text of `divided` at B | equal | 1 | code verification |
| N1 | c3 | the generators still refused (`annulus_3d_stage`, `annulus_3d_cylindrical_interface`, `annulus_3d_sector_cylindrical_interface`, `annulus_3d_sector`, `axial_fan_sector`, `box_3d`), and built `annulus_3d_stage` and `annulus_3d_sector`: one diagnostic at `initial.method` with the text of B, written out in the test | equal texts, 8 of 8 | the acceptance (c3) | equal | 1 | unchanged default output |
| N2 | c1 | P1 to P3 with `initial.method = "uniform"` | both hashes differ from A1's, 3 of 3 | negative control of A1 and A3 | differ | 1 | code verification |
| D1 | c3 | `rcfd-api`: `baseline_hashes`, `case_hashes_w48u`, `w48v_case_hashes`, `init_methods`, `pipe_sweep`, `case_schema_page` | 0 failed, files unedited | the acceptance (c3); rule 3 | 0 | 1 | unchanged default output |
| D2 | c3 | `rcfd-mcp`: `build_mesh_annulus_pipe_f1091`, `refine_built_mesh_f1099` | 0 failed but for `c3_both_paths_refuse_at_the_same_key` of the second, which fails at its `pipe_sweep` line alone until the edit below is approved | the acceptance (c3); rule 3 | as stated | 1 | unchanged default output |

**The registered run**: T once with `--nocapture`, then D1 and D2 once each, release profile, `CARGO_BUILD_JOBS=2`, few test threads, on the commit that holds code and test, after F-1099's own run and when the lead says the machine is free. Beside it, by rule 7:
`rustfmt --check` on the changed files, clippy of `rcfd-api` and `rcfd-mcp` with `-D warnings`, `git apply --check` of every `*.mutation.patch`, `docs_site`, the proposal check and `process_report.py --check`.
A compile error of T is mended before its run; that is not a run. If F-1099's run changes its code, this branch is moved onto the result first, and an addendum says so.

## Negative controls and mutations

N1, N2 and A4 are the controls. A1 alone cannot see a count left undivided, because both paths share `divided`; A2 and A3 are there for that. Mutations, each on a scratch copy, run once against T:

| Id | Mutation | Caught by |
|---|---|---|
| MU1 (committed) | `mesh.nz` is not divided for `pipe_sweep` | A2, A3, A4 |
| MU2 | the built path still refuses `pipe_sweep` | A1, A4 |
| MU3 | `annulus_3d_sector` is added to `COARSENABLE` too | N1 |

## Existing tests that assert today's refusal

One, not edited here; it is for the maintainer:

- `crates/rcfd-mcp/tests/refine_built_mesh_f1099.rs`, line 625, in `c3_both_paths_refuse_at_the_same_key` (row C3 of ADR 1343). The line is `(m(13).0, m(13).1, 2, "initial.method"),`. Its pipe has the counts 5, 3, 4, so with F-1285 both paths refuse it at the factor.
  Needed: `(m(13).0, m(13).1, 2, "initial.coarse_factor"),`.

Found by a search of `crates/*/tests` for `pipe_sweep` and for the coarse method; no other test joins the two. F-1099's own registered run is on its own branch, without F-1285, and is not touched by this.

## Decision rule

**Done** if every row is met in its one run, every mutation is caught and the edit above is approved and made; **partial** if a row is missed with its cause known, or the edit is open; **todo** otherwise. A difference in A1 or A3 is a known miss with a diagnosis, never a tolerance.
With A1 met, F-1099's clause for the pipe is met too; the lead decides on that item's state.

## Not covered

How many fine iterations the method saves on a pipe (no number is claimed); the other families the method refuses; `mesh.scale` and `mesh.transform` on a built pipe, whose steps are family-independent and are checked by C2 of ADR 1343.

## Open questions for the maintainer

1. **The one-line test edit above.** (a) Approve it as written (recommended: the refusal it asserts is what this item removes, and the line still checks that both paths refuse at one key). (b) Drop the pipe line from C3; A4 covers it.

## Amendment 1 (2026-12-22, before any compilation and any run): no existing test is affected

The lead decided that `refine_built_mesh_f1099.rs`, unmerged and never run, is not an existing test yet. Amendment 2 of ADR 1343 took its `pipe_sweep` row out of C3, and F-1099's branch with that change is merged here. Therefore:

- **D2** has no exception any more: 0 failed in both files, `c3_both_paths_refuse_at_the_same_key` included.
- **Existing tests that assert today's refusal**: none. The edit listed above is not needed, and open question 1 is closed.
- **Decision rule**: done no longer waits for that edit, and an open edit is no longer a reason for partial. The rest stands.
- **A4** already holds the refusal of the 5, 3, 4 pipe at `initial.coarse_factor`, on both paths; no row is added.

## Amendment 2 (2026-12-22, before any compilation and any run): the base of the run

F-1099's registered run is made (ADR 1343, addendum 2). Its library code did not change; its test got a corrected R5 beside the old one, which is ignored. The branch with the results is merged here, and D2 runs `refine_built_mesh_f1099` in that form. No row or limit changes.

## Amendment 3 (2026-12-22, after a void run on 70ecbd0f6, before the corrected run): the run linked another tree's library

The first run of T, on 70ecbd0f6, did not test F-1285. It shared the target folder of F-1099's worktree and its scratch copy. Cargo recompiled `rcfd-mcp` alone (its build log names no other crate) and linked the `rcfd-api` left there by F-1099's last mutation, because `init.rs` of this branch
is older than that build. T gave 1 of 5: every pipe was refused with the text of the base, although `COARSENABLE` of this branch names `pipe_sweep`; N1 passed. D1, D2, the unit tests and clippy of that run used the same folder and are void too, whatever they gave. The logs are kept in the scratch folder.

Corrected set-up, by rule 2: a target folder of this branch's own, empty at the start, and the whole registered run once more on the commit that holds this amendment. The mutations run after it, from the scratch copy, in that folder: a mutated file is newer than any build, so it is compiled,
and the log of each must name `rcfd-api`. Test, code, rows and limits do not change.

F-1099's results are not touched by this: its registered and corrected runs were made in that folder before a second tree used it, and each of its mutations showed its own effect.

Beside it, D2 of the design goes one step further: the paragraph of `docs/case-schema.md` said that the method takes generated meshes only, which F-1099 made untrue; it now names the built files too.

## Addendum 1 (2026-12-22): results

Corrected run on de97fa8b0 (amendment 3), release, `CARGO_BUILD_JOBS=2`, two test threads, in this branch's own target folder; the build log names `rcfd-io`, `rcfd-api`, `rcfd-workspace` and `rcfd-mcp`, all compiled from this worktree. The library code and T are those of 700a186a9, unchanged since.

| Id | Limit | Measured | Met |
|---|---|---|---|
| A1 | equal, 3 of 3 | equal at the start and after 5 iterations, 3 of 3 | yes |
| A2 | as stated, 3 of 3 | counts 2, 2, 2; 2, 2, 3; 2, 2, 2; no other key; cells 320 to 40, 480 to 60, 1080 to 40 | yes |
| A3 | 0 differing bits, 3 of 3 | 0 of 1280, 0 of 1920, 0 of 4320 values | yes |
| A4 | equal texts, 6 of 6 | 6 of 6, the 5, 3, 4 pipe on both paths among them | yes |
| N1 | equal texts, 8 of 8 | 8 of 8 | yes |
| N2 | differ, 3 of 3 | both hashes differ, 3 of 3 | yes |
| D1 | 0 failed, files unedited | 6 files, 0 failed (`baseline_hashes` 3 passed) | yes |
| D2 (amendment 1) | 0 failed | 0 failed, `c3_both_paths_refuse_at_the_same_key` included | yes |

**Mutations**, on a scratch copy of de97fa8b0; each log names `rcfd-api` as compiled: MU1 by A2, A3 and A4; MU2 by A1 and A4; MU3 by N1. 3 of 3 caught.

**Beside it**: `rcfd-api --lib` 169 passed, 0 failed; clippy of `rcfd-api` and `rcfd-mcp`, all targets, `-D warnings`: clean; `rustfmt --check` of the changed files: clean; `docs_site`: 2 of 2 passed, with this addendum in the page.

**Deviations**: the void first run (amendment 3); one more sentence in `docs/case-schema.md` than D2 of the design names.

**Not run**: the hosted full gate. **Not claimed**: how many iterations the method saves on a pipe.

Actual size: done; 0 further registrations; 0 heavy runs; 0 questions for the maintainer; the bytes read were not measured.

**Decision by the rule: done.** Every row is met, every mutation is caught, and the edit the rule named is closed by amendment 1. The first run is not counted as a run of the checks, because it did not contain the code under test; if the lead reads rule 2 otherwise, the item is partial for that reason alone.
The pipe clause c5 of ADR 1343 is met by A1.

### For the lead: roadmap entries

Proposed status: done.

> ADR 1344, 2026-12-22, done: initial.method = coarse takes pipe_sweep on the generator path and on a built pipe, dividing mesh.nx, mesh.ny and mesh.nz by initial.coarse_factor; on a periodic and two open pipes the built file gives the generator path's bits at the start and after 5 iterations, and the start equals a transfer done by hand with 0 differing values; the families without the method keep their refusal texts (8 of 8), defaults keep their bits, 3 of 3 mutations caught.

## Addendum 2 (2026-12-22): the schema doc of initial.coarse_factor names built meshes

The lead decided this; it is not an answer of the maintainer: the text is in no golden, no generated page and no test, so it needs no approval. The second text of ADR 1343, addendum 1, is therefore made here, with the wording proposed there, in `crates/rcfd-api/src/schema.rs`; the row of `initial.coarse_factor`
in `docs/case-schema.md` says the same. The first text, the description of `refine_case_mesh` with its golden, stays with the maintainer.

Run after the edit, release, `rcfd-api` compiled anew: `baseline_hashes` 3 passed, `case_schema_page` 2, `ui_byte_identity_adr0730` 5, `ui_metadata_adr0730` 7, `docs_site` 2; 0 failed. The `docs_site` run was made before this addendum was written; it has no link.
