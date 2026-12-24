# ADR 1431: F-1353 registration: a restart file goes from one system to the other

Status: **REGISTERED 2026-12-23, written before any code of F-1353 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief `docs/adr/briefs/f1353-restart-across-systems.md` ([the brief](briefs/f1353-restart-across-systems.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1353-restart-across-systems` on a16e85d69 ("the base", `lead-batch20-1223`), scratch folder `E:/projects/cfd/w49i-work/f1353-scratch`.

Size (agent): done; 0; 0; 0; 200000

## The acceptance, by clause

- **a.** A restart file written on Windows continues on Linux, and the other way round, where the two meshes have the same topology and their points differ by no more than a registered bound on rounding.
- **b.** The program says so in one message that names the largest difference.
- **c.** A mesh that differs by more is refused as today.
- **d.** On one system every restart keeps its bits.
- **e.** The two tests `o2` of `laminar_restart_f1317` (`rcfd-api` and `rcfd-cli`) pass on Linux unedited.
- **f.** At least two mutations.

## What is there

A restart compares one number: the 64-bit hash of the mesh (`Mesh::content_hash`: the bits of the points, the topology, the patches, the zones, the node sets) in `meta.mesh_hash` with that of the run. One last digit of one point changes it. `load_checkpoint`, `load_restart` and `load_turbulent` refuse the file; `restart_from` refuses a turbulent file and
transfers a laminar one to the "other" mesh, which starts the count of iterations anew. Since ADR 0031 the file also holds the mesh itself, with the bits of its points. `sin`, `cos` and the like come from the C library of the system, and those of Windows and Linux differ in last digits.

## The look beforehand: which bits differ

101 generated meshes, each built on Windows and on Linux (WSL, glibc 2.35) from the same source: the tracked cases, the cases of F-1317, a nozzle, a pipe, a stage, and the 120 mm fan in two designs and three sizes with two c-grid constructions. The number of cells, the faces and the zones were equal in every pair. d is the largest difference of one coordinate, R the
largest coordinate of the mesh, h the shortest edge at the point.

| Meshes | Pairs | largest d/R | largest d/h |
|---|---|---|---|
| equal to the last bit | 58 | 0 | 0 |
| closed forms (cylinder, o-grid, sector, pipe, nozzle, stage) and one iterated c-grid | 31 | 1.6e-12 | 1.1e-9 |
| of these, the case of `old_rotating.rcfd`: 12 of 138 points | 1 | 1.1e-16 | 4.2e-15 |
| the 120 mm fan with `offset_seam` or `offset_seam_refinable` | 12 | **5.9e-5 to 2.8e-2** | **5.8e-2 to 37** |

The last row is not rounding. The mesher takes decisions that hang on a last digit (ADR 1422 amendment 1), and then the points move by up to many cells although the topology is the same. These pairs are different meshes, and a restart between them must stay refused. **So this item does not carry a restart of such a fan from one system to the other.** Equal topology alone would have let them through, which is why the bound matters.

## Design

**D1. The rule.** Only when the hashes differ and the file holds a mesh: that mesh is read and must have the hash in `meta.mesh_hash`. The two meshes are the same up to rounding when

1. the topology is equal: number of points, faces with their points, owners, neighbours, patches, cell zones and face zones; and
2. every point p satisfies |d_p| <= 1e-10 R and |d_p| <= 1e-6 h_p, with |d_p| the distance between the two positions, R the largest absolute coordinate and h_p the shortest edge of nonzero length at p, both of the mesh of the run.

**The two numbers.** Rounding in the table reaches 1.6e-12 R and 1.1e-9 h; the smallest real difference is 5.9e-5 R and 5.8e-2 h. 1e-10 lies a factor 60 above the first (36 with the distance in place of a coordinate) and 6e5 below the second; 1e-6 a factor 900 above and 6e4 below. The second part is there for thin cells: a face area or a distance between centres is made of edges, so its relative change is of the order of d/h, at most
some 1e-6. The first keeps the change of position itself far below any input that a user types with up to nine digits.

**D2. What happens then.** The file is taken as one of the same mesh, in all four places above: steady, transient, turbulent, and a steady file that starts a transient run. The state is restored as it is. The flux `phi` keeps its sum over each cell, which depends on the topology alone. The run keeps its own mesh, and a file that it writes holds its own mesh, so differences do not add up over several crossings.

**D3. The message.** One `warning` of the new kind `restart_mesh_rounding`, with the field `largest_difference` (in the unit of the mesh) and a sentence that names it. The report of `restart_from` gets the field `mesh_rounding` with the same number. Nothing is said when the restart fails for another reason.

**D4. Equal hash.** The path of today: no mesh is read, no comparison, no message.

**D5. Refused as today**, with the words of today (a laminar `restart_from` transfers, as today): a difference above D1, another topology, a file without a mesh (`save_checkpoint`, or older than ADR 0031), a mesh in the file that does not have the hash of its `meta`. The last includes a mesh with node sets, which the file does not hold.

**A consequence on one system.** The file does not say where it was written. A case whose geometry was edited by less than the bound, or a mesher that changed last digits between two versions, was refused or transferred before and now continues, with the message. A restart on the same mesh is not touched.

## Checks

"Bits" are those of velocity, pressure, flux, time and turbulence fields. The two-system files are written by the program on each system for three small sectors (steady laminar, transient PIMPLE, steady k-omega SST) and committed under `crates/rcfd-api/tests/f1353/`, so that each system always reads one file of the other. 1e-8 is the row "Same discrete problem by two routes" of `docs/process/tolerances.md`.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| A1 | a, b | both files of each of the three sectors, by `load_restart` and `restart_from`, on Windows and on Linux: state after loading has the bits of the file; exactly one message when the mesh of the file has another hash, none when it is equal; the other system's file has another hash | as stated | clauses a, b | met | exact | code verification |
| A2 | a | the file of the other system, continued for 12 steps, against the file of the own system, continued for 12: largest difference of u, p, k, omega over the largest value | 1e-8 | tolerances.md | 1e-10 | 100 | code verification |
| A3 | a | a steady file of the other system starts a transient run: `initialised`, flux with the bits of the file, one message | as stated | clause a | met | exact | code verification |
| B1 | b | the number in the message and in the report is the largest distance, computed by the test from the two meshes; `rcfd run --continue-from` and `--restart-from` print one line with it | equal; 1 line | clause b | met | exact | code verification |
| N1 | c | planted in the file: one point moved by 0.9e-10 R (accepted) and by 1.1e-10 R (refused) in a mesh with h > 1e-3 R | as stated | D1 | met | exact | code verification |
| N2 | c | planted: cells 1e-5 R thin, one point moved by 0.9e-6 h (accepted) and by 1.1e-6 h (refused) | as stated | D1 | met | exact | code verification |
| N3 | c | planted, with equal points: a patch with another name, another cell zone, another order of the points of a face, and points equal but the mesh of the file not that of its hash; a file without a mesh | refused with "different mesh" | D1, D5 | met | exact | code verification |
| N4 | c | a refused laminar file through `restart_from` is `transferred`; a refused turbulent one is an error; no message of the new kind; after an error the simulation has its bits | as stated | D5 | met | exact | code verification |
| D1 | d | existing tests, unedited, on Windows: `laminar_restart_f1317` (both crates), `turbulent_restart_f1314`, `restart_w19c`, `runctl`, `interpolate`, `chain_w19c`, `numbering_key_f1309`, `component_diagonal_f738`, `w19c_run_control`, `run_control` | pass | clause d, rule 3 | pass | exact | unchanged default output |
| E1 | a, e | hosted `ubuntu-24.04`, a selected run of `gate.yml`: the new tests of both crates and `laminar_restart_f1317` of both crates | pass | clause e | pass | exact | code verification |
| Q1 | rule 7 | `--lib` of `rcfd-api`, `docs_site`, fmt, clippy `-D warnings`, every mutation patch applies, `process_report.py --check` | pass | rule 7 | met | exact | code verification |

**Mutations.** V1: part 2 of D1 without the bound on R (N1 must fail). V2: without the bound on h (N2 must fail). V3: patches and zones not compared (N3 must fail). V4: no message (A1 must fail). V1 is committed as `crates/rcfd-api/tests/restart_across_systems_f1353.mutation.patch`.

**Decision rule.** Done if every row holds and the mutations are caught. Else partial.

**Not covered.** The 120 mm fan with the two `offset_seam` constructions (above). macOS and other processors. Interpolation from a source case (`interpolate_from`, `restart.source_case`), stores of time series and design states, which compare the hash as before. That a continued run has the bits of a run on one system: the solver itself calls the C library, so it cannot.

## Amendment 1 (2026-12-23), written before the corrected run: an assertion of the test, not of the table

The first run on Windows at c5280baf8 passed A2, A3, N1 to N4 and the command line's B1, and stopped A1 at its first file. The test also asked `Simulation::iteration()` for 12 right after loading. This function gives the number of the last step that this process made, so it is 0 after every restart until a step is made, on the base as well. Row A1 of the table does not ask
for it. The assertion goes; in its place the file that the test saves right after loading must hold the count 12, which is the count the solver goes on from. No limit, no row and no product code changes. The other rows are not run again for this on Windows; the whole file runs on Linux in E1.

## Addendum 1 (2026-12-24): results

Windows runs on this machine; the hosted Linux run is 51450884415 at 03a008da6 (`ubuntu-24.04`, a selected run of `gate.yml`), which has the final product code and tests. The new tests of `rcfd-api` were also run once in WSL (glibc 2.35) to read the numbers, which a gate log does not show for passing tests.

| Id | Limit | Measured | Met |
|---|---|---|---|
| A1 | bits of the file; one message exactly for the file of the other system | met for the three sectors by both ways, on Windows (after amendment 1), WSL and hosted Linux. The largest difference is 2.2e-16 in each, 1.1e-16 of R | yes |
| A2 | 1e-8 | 8.7e-15 on Windows, 8.1e-15 in WSL (k and omega of the SST sector); passes hosted | yes |
| A3 | as registered | met on the three | yes |
| B1 | equal; 1 line | equal in message and report; one line for `--continue-from` and `--restart-from`, none for the own file | yes |
| N1 | 0.9e-10 R taken, 1.1e-10 R refused | met, three sectors | yes |
| N2 | 0.9e-6 h taken, 1.1e-6 h refused | met | yes |
| N3 | refused with "different mesh" | the five plants refused, the control taken | yes |
| N4 | as registered | met | yes |
| D1 | pass | 12 existing test files, 72 tests, none edited, 0 failures | yes |
| E1 | pass | 21 passed, 0 failed, 1 ignored (the test that writes the files); both `o2` tests are among them, unedited | yes |
| Q1 | pass | `--lib` 180 passed, `docs_site` 2 passed, clippy and fmt clean, every mutation patch applies; `process_report.py --check` names only `docs/adr/index.md` (the lead's) | yes |

**Mutations.** V1 is caught by N1 alone, V2 by N2 alone, V3 by N3 alone, V4 by A1 and also by A3, N1, N2 and N3, which count the message. V1 is committed.

**Deviations.** Amendment 1. The files under `tests/f1353` were written with c5280baf8's product code before it was committed, on Windows and in WSL, by the ignored test `write_the_files_of_this_system`.

**What it does not give.** The 120 mm fan with `offset_seam` or `offset_seam_refinable` is still refused (with a turbulence model) or transferred (laminar) between the systems, since its two meshes really differ. A way out would be a run that takes the mesh out of its restart file instead of generating it; that is not registered here. The bound rests on 101 meshes and on two C libraries.
The crossing itself was run with one generator, the sector, where 2.2e-16 separates the meshes; larger rounding (the iterated c-grid, 1.6e-12 R) was measured but no restart was run across it. No energy equation, mixing plane or components were in a crossing.

**Item 51.** Two of the four skip rows proposed in ADR 1418, those of the two `o2` tests of `laminar_restart_f1317`, are no longer needed: both tests pass on Linux.

**Decision by the rule: done.**

Size (agent), actual: done; 0; 0; 0; 220000

### For the lead: roadmap entries

> Status: done.

> Note: ADR 1431, 2026-12-24, done: a restart file goes from Windows to Linux and back where the meshes have the same topology and no point differs by more than 1e-10 of the size of the mesh and 1e-6 of its shortest edge; one warning names the largest difference, and a mesh that differs by more is refused as before. The 120 mm fan with offset_seam stays refused, because its meshes on the two systems differ by 6e-5 to 3e-2 of their size. Both o2 tests of laminar_restart_f1317 pass on Linux (hosted run 51450884415), so their two proposed skip rows are not needed.

The same entries are in `docs/roadmap/proposals/1431-F-1353.json`.
