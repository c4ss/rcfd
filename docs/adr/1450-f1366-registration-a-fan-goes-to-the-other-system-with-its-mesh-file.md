# ADR 1450: F-1366 registration: a fan goes to the other system with its mesh file

Status: **REGISTERED 2026-12-24, written before any code of F-1366 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief `docs/adr/briefs/f1366-restart-mesh-from-file.md` ([the brief](briefs/f1366-restart-mesh-from-file.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1366-restart-mesh-from-file` on e6202de41 ("the base", `lead-batch20-1223`), scratch folder `E:/projects/cfd/w49i-work/f1366-scratch`.

Size (agent): done; 0; 0; 1; 160000

## The question

The brief asks for a key only if the existing mesh file route does not give the same more simply. By reading, it does, for the fan. This ADR registers the checks that show it. If they hold, the item ends with a recipe in the docs and no key.

## What is there

- **Writing the mesh.** The project tool `build_mesh` (F-1088, F-1096; ADR 1029) takes the family `axial_fan_sector` with every key of `mesh.fan`, calls the generator of the case unchanged and writes `meshes/<name>.rcfdmesh`. This file (ADR 0944) stores the bits of the points, the faces, patches with their periodic partner and rotation, and the zones. It also stores the recipe: the family and every parameter.
- **Reading it.** `mesh.source = "file"` with `mesh.file` takes that file as it is.
- **The restart.** The hash of the mesh is then the same on both systems, since the same bytes are read. `offset_seam`'s decisions are not taken again.
- **What depends on the generator.** For the fan nothing beside the mesh: no solver setting, boundary condition or report reads `mesh.generator` or `mesh.fan` after the mesh is built. Initial fields from a coarse pre-solve do, but a restart has none.
- **Two routes that do not serve.** `rcfd convert` writes an OpenFOAM folder, whose reader and writer know no rotation of a cyclic pair, so the seams of a sector lose theirs. It gives no message (seen with the case of ADR 1431: `converted 28617 cells`, `check-mesh`: `mesh ok`). And `mesh.file` does not take the restart file itself, whose container has another `format`.

## The recipe

1. On the system on which the fan was run, call `build_mesh` with the family `axial_fan_sector` and the keys of the case's `[mesh.fan]`. Its mesh is that of the run, bit for bit, as long as the program and the system are the same.
2. In the case, set `mesh.source = "file"` and `mesh.file`; leave everything else.
3. Take the case, the mesh file and the restart file to the other system and continue with `rcfd run --continue-from`.

It works for a run that is already stopped, since step 1 makes the mesh again. Whoever plans to change systems makes the file before the first run.

**What it does not give, and a key would.** With only the restart file at hand, and no longer the system that wrote it, there is no way back to the mesh. That is the open question at the end of this ADR.

## Checks

The fan is the 120 mm fan of ADR 1431, `default` with the counts S1 (28 617 cells), `offset_seam`, k-omega SST, a rotating frame at 3000 rpm, `simplec` with `upwind` and both relative tolerances of the linear solvers 1e-10. "The run" makes 12 iterations, writes a restart file and makes 12 more. Differences are the largest over the field, over the largest value of the field.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| R1 | patches, zones, pairs | the mesh in the file of `build_mesh` against that of the case's generator, by `mesh_differences` (points, faces, patches, partners, rotations, zones, volumes) | no difference | brief; ADR 0944 D7 | 0 | exact | code verification |
| R2 | goes on | one system: the restart file of the generator's case is continued for 12 iterations by the case that names the mesh file, against the uninterrupted run | equal bits of u, p, flux, k, omega, nut; `restart` = `exact`; no message about the mesh | ADR 1383, ADR 1431 D4 | 0 | exact | code verification |
| R3 | goes on, bound | Windows to Linux and Linux to Windows: the same with the mesh file and the restart file of the other system, against that system's uninterrupted run; u, p, k, omega | 1e-8 | tolerances.md, "Same discrete problem by two routes" | 1e-10 | 100 | code verification |
| R4 | why | the same restart with the generator's mesh of the other system instead of the mesh file | refused as another mesh | ADR 1431 D5 | refused | exact | code verification |
| R5 | fits the case | a boundary of the case that names no patch of the file | an error located at that boundary, naming the patch | brief | met | exact | code verification |
| R6 | where from | `inspect_mesh` of the case names the file, and of the file the family and `c_grid_construction` | as stated | brief | met | exact | code verification |
| R7 | recipe | the rotation of the seams after `rcfd convert` to an OpenFOAM folder | absent, so the docs warn of this route | the section above | absent | exact | code verification |
| Q1 | rule 7 | no product source changed; `docs_site`, fmt, clippy `-D warnings` of `rcfd-workspace`, every mutation patch applies, `process_report.py --check` | pass | rule 7 | met | exact | code verification |

R3 and R4 need files of several megabytes per system. They stay in the scratch folder and are not committed: an ignored test writes them, another continues from them. Linux is WSL (glibc 2.35) on this machine. R1, R2 and R5 to R7 are committed and run on Windows and in a hosted `ubuntu-24.04` run.

**Mutations.** V1: the native file is read without the rotation of its patches (R1 must fail). V2: a file's mesh is never the mesh of the run (`mesh_of_file` gives `Other`; R2 must fail). V1 is committed as `crates/rcfd-workspace/tests/fan_mesh_file_restart_f1366.mutation.patch`.

**Decision rule.** If every row holds and the mutations are caught, the item ends with the recipe in `docs/run-control.md` and no key. If R1, R2 or R3 fails, the route does not serve; the item stays partial and the key is registered next.

**Not covered.** `case.facts` says the number of cells and not where the mesh came from, for any case; the clause is met by `inspect_mesh` and the case's text only. Other generators: `build_mesh` has families for many, not for all. `mesh.transform` and `mesh.exclude` act after the file is read and are not tried. The flow itself: 24 iterations are far from converged.

## Open questions for the maintainer

1. **A key that takes the mesh out of the restart file.** (a) No key: the recipe. (b) A key `restart.mesh = "file"`, for the case that the system that wrote the file is gone. Recommendation: (a), until somebody needs (b); a restart file of the 120 mm fan holds the mesh in any case, so nothing is lost by waiting.
