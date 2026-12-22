# ADR 1297: F-1044 registration: deforming rotor walls that do not depend on how the mesh is numbered

Status: **REGISTERED 2026-12-22, written before the code is in the branch and before the registered run.** The numbers under
"Probe" come from a scratch copy and are exploratory. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief
`docs/adr/briefs/f1044-point-numbering.md` ([the brief](briefs/f1044-point-numbering.md)) and two messages of the lead (the merge of
`lead-batch6-1222`; row K), under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch
`f1044-point-numbering`; the fixed commit of every comparison is 1df674296. Scratch folder
`E:/projects/cfd/w49i-work/f1044-point-numbering-scratch`.

Size (agent): done; 0; 1; 0; 300000

## Why

F-1044 is partial: with the axial wave registered in ADR 1294 the generator case and the same mesh read from a Gmsh file differ
by `1.2e-5` in velocity and `2.4e-5` in pressure, limit `1e-12`.

## What was read

The brief, the rules; ADR 1294 whole; ADR 1290 and 1292 by their lines on the steps used here; `docs/process/tolerances.md`. Sources: `motion.rs`,
`sliding.rs` and `sliding/deforming.rs` of rcfd-mesh; `ale.rs`, `sliding_deforming.rs`, `motion_mesh/deforming.rs`, `diffusion.rs`,
`convection.rs`, `gradient.rs`, the momentum predictor in `pimple.rs`, `Symmetry` in `bc.rs` of rcfd-fv. No external source.

## Probe (exploratory, on a scratch copy): ADR 1294 named the wrong cause

Amendment 2 of ADR 1294, which I wrote, and the lead's note after it say that the difference comes from the diagonal along which
`swept_volumes_about` cuts the quad swept by an edge. **That was not checked, and it is wrong for this row.** With the mean of both
diagonals the rows I1 and I2 miss by the same `1.151e-5` and `2.387e-5`.

Compared term by term in the second step, on the same faces in the same order: cell volumes, face areas, mesh flux, old flux, wall
velocities, gradients and matrix coefficients agree to rounding. The right-hand side of the **axial momentum** does not, by `8e-9` in one
cell at an end plane, so by one face. The cause:

- `Symmetry` gives the velocity component `k` the coefficient `a = 1 - n_k^2`. On a plane normal to the axis that is 0 for the axial
  component, or `1e-16`, by the rounding of the face normal.
- `laplacian` (`diffusion.rs`, `co.a == 0.0`) adds the explicit non-orthogonal flux of a boundary face only where `a` is exactly
  0. So that term is there or not by the last bit of the normal.
- The Gmsh reader starts the loop of a face at another corner, which changes that bit. The term is zero where the line from the cell centre to the face
  is normal to the face; an axial displacement tilts it. That is why a wave without axial part agreed.

`pressure_bc` has the same question and takes `a < 1e-12` as zero, with a comment that gives this reason.

Both causes exist. P3, axial wave, 25 steps, largest velocity difference over the largest velocity:

| | generator against Gmsh | renumbered, order 1 | renumbered, order 2 |
| --- | --- | --- | --- |
| as today | `1.2e-5` | `1.2e-5` | `1.2e-5` |
| mean of the diagonals alone | `1.2e-5` | `1.2e-5` | `1.2e-5` |
| symmetry planes by tolerance alone | `1.3e-14` | `6.4e-15` | **`9.5e-7`** |
| both | `1.3e-14` | `6.2e-15` | `8.4e-15` |

"Renumbered" is the generator's pair with its points in a random order and the loop of every face started at a random corner. The import happens to
keep the diagonals that matter; a mesh in general does not. Nothing else was found to depend on the numbering above rounding: not the cell
geometry, the interface overlap, the smoothing solve or the order of the sums. The order of the cells and faces is the same in all these
meshes and was not varied. All rows of ADR 1294 were met on the copy with both, and the new rows below as well.

## Design

- **D1, the swept volume.** `rcfd_mesh::motion::EdgeCut`: `ByNumber`, the default, is today's diagonal; `Mean` is the mean over both. That
  is the volume under the surface the straight edge sweeps when its two ends move at constant velocity. Reversing the edge changes the
  sign alone, so the two faces that share it still cancel in each cell. New: `swept_volumes_cut`, `move_mesh_cut`, `SlidingMesh::set_edge_cut`; the
  present functions call them with `ByNumber`.
- **D2, the symmetry plane.** `PimpleSettings::rounded_symmetry`, off by default: the momentum predictor takes a boundary coefficient
  `a` below `1e-12` as 0, the bound of `pressure_bc`. The term is then always there on an axis-aligned plane, which is right: the normal velocity
  has a fixed value there.
- **D3, who asks for them.** `DeformingRotorJoin::independent_of_numbering()` switches both on in every step that starts or ends
  displaced and `rounded_symmetry` off in the others, so a run without displacement keeps the bits of the sliding run (Z1). A case with
  `[dynamic_mesh.wall_displacement]` always takes this form; the table is new and unpublished, so it needs no key, and the schema does not change.
  The library's `DeformingRotorJoin` without the call is as before.
- **D4, an existing test is edited**, as the brief names: the library run of `sliding_deforming_case_f1044.rs` (`library_on`)
  gets the call of D3, because the case it is compared with has it. One line, in a commit of its own, no limit touched.
- **D5, not changed.** Every other path: plain sliding, dynamic meshes, static meshes with symmetry planes. A tilted mesh with symmetry planes has the
  dependence on the last bit there too, today; proposed as a follow-up, because it changes default bits.

## Checks

One registered run, after the code compiles and clippy is clean: `sliding_deforming_case_f1044.rs` with its ignored `i1_i2_with_an_axial_wave_known_miss`, and the
new `sliding_point_numbering_f1044.rs` with its ignored record of N4. Set-ups, pairs and tolerances are those of ADR 1294 as last
corrected there (I3 in, B1 with `component_diagonal = "corrected"`), and I1, I2 on P3 **as first registered, axial wave included**. Differences are the
largest over the largest value of the reference, over every step, unless said.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| I1, I2: generator against Gmsh with the axial wave, P3 with the axis along z and x, P: cell centres, velocity, pressure | `<= 1e-12` | acceptance; ADR 1294 | 1.4e-13 (probe) | 7 | code verification |
| I1b, I2b, I3: the rows of ADR 1294 amendment 2 | `<= 1e-12` | ADR 1294 | 1.5e-13 (probe) | 7 | code verification |
| T1, T2: the case against the library run | `<= 1e-12` | ADR 1294 | 1.2e-13 (probe) | 8 | code verification |
| W1: wall points, m | `<= 1e-12` | ADR 1294 | 5e-16 | 2000 | code verification |
| M1: `sliding_gcl` of T1, T2 and of the runs of I on P3 | `<= 1e-12` | acceptance; ADR 1294 | 1.1e-14 | 90 | code verification |
| M2, M3: interface against wall flux | `<= 1e-10` | ADR 1294 | 1.5e-11 | 6 | code verification |
| B1b: breathing cylinder | `<= 2e-2` | ADR 1294 | 8.5e-3 | 2.3 | code verification |
| Z1, R1, R2, V1 | as ADR 1294 | ADR 1294 | met | exact | code verification |
| R3, D1, D2 | as ADR 1294 | ADR 1294 | met | exact | unchanged default output |
| N1: `EdgeCut::Mean`, 20 steps of a 5 x 4 x 3 box whose points all move at random: `abs(V1 - V0 - sum W)` of every cell over the mean volume; the two cuts must differ by more than `1e-4` of a cell | `<= 1e-12` | acceptance; ADR 0033 G1 | 4e-16 | 2000 | code verification |
| N2: a cube face moves by `d` and one end of its lower edge rises by `h`: its volume against `d (1 - h/4)`, 12 point orders; by the numbers it must be `d (1 - h/3)` or `d (1 - h/6)`, both seen | relative `<= 1e-12` | tolerances row 2 (rounding alone separates them) | 4e-16 | 2000 | code verification |
| N3: P3, axial wave, library run: two random orders of the points, with random first corners of the face loops, against the generator's: velocity, pressure after 25 steps; without D3 they must differ by more than `1e-7` | `<= 1e-12` | the brief | 6.3e-14 | 15 | code verification |
| N4: default bits against 1df674296: the hash of `swept_volumes` over the steps of N1; the hash of velocity, pressure and flux of the library run without D3 (one machine, ignored in the suite) | equal | acceptance; rule 3 | equal | exact | unchanged default output |
| K: `Simulation::set_sliding_keep_interface_flux(true)` on the case, at 1 and 0 rad/s: returns `Ok`; velocity, pressure, flux against the run without it | equal bits | the lead's message; ADR 1292 D4 | equal | exact | code verification |
| K0: the 0 rad/s run of K against `move_mesh_cut` and `step_ale_with_walls` on the joined mesh frozen at angle 0, with the same wall displacement: velocity, pressure | `<= 1e-12` | the lead's message; ADR 1290 T1 | 0 | large | code verification |
| X0 unedited but for D4: X0 of ADR 1294; `--lib` of rcfd-mesh, rcfd-fv, rcfd-api; `ale_gcl`, `ale_flows`, `mesh_smoothing`, `w34c_symmetry`, every `sliding_*` file of rcfd-fv; `sliding_keep_flux_f1251` of rcfd-api; `baseline_hashes`; `docs_site` | pass | rules 3 and 7 | pass | exact | unchanged default output |

Rows I, N3 and K0 compare runs of the same solver, so they show that the numbering does not matter and not that the step is right; N1, N2, W1
and B1b show that. The ignored test keeps its name and its text "known miss" although it should now pass: changing it is an
edit the brief does not name, and is held for the lead. The new file has the same rows on P3 in the suite.

### Mutations

Each in a copy with a build folder of its own.

- MN1 the case without D3: I, T1. Committed as `sliding_point_numbering_f1044.mutation.patch` (row I).
- MN2 D3 with the cut by the numbers: N3 (order 2).
- MN3 D3 without `rounded_symmetry`: I, N3.
- MN4 `EdgeCut::Mean` taking one of its diagonals by the order in the loop: N1.
- MN5 `rounded_symmetry` left on at zero displacement: Z1, if the bits show it; else recorded as not caught.
- MN6 the cut not passed to the step without turning: K0.
- MN7 the default cut turned to `Mean`: N2, N4.

## Decision rule

Every row met in this one run and each mutation caught (MN5 as said): F-1044 is **done**. A miss is recorded as a miss with its limit and
the item stays **partial**. No amendment can make this run count.

## What is not covered

Another order of the cells or faces (it changes the order of the sums and the preconditioner); a small `dt`, where the
pressure carries rounding over `dt^2` (ADR 1294, probe); plain sliding and dynamic meshes, D5; and what ADR 1294 lists.

## Addendum 1 (2026-12-22): results

**Verdict by the decision rule: done.** Every row was met in the one registered run, at fb8a318f4, with no amendment of a set-up or a limit.

| Check | Limit | Registered run |
| --- | --- | --- |
| I1 P3, axial wave: centres, velocity, pressure | `1e-12` | `4.6e-16`, `1.3e-14`, `1.3e-13` |
| I2 P3 about x, axial wave | `1e-12` | `4.6e-16`, `1.3e-14`, `1.4e-13` |
| I1 P | `1e-12` | `4.7e-16`, `1.0e-14`, `1.5e-13` |
| I1b, I2b, I3 | `1e-12` | at most `1.2e-13`; I3 0 |
| T1; T2 | `1e-12` | 0; at most `1.2e-13` |
| W1, m | `1e-12` | `5.0e-16` |
| M1 | `1e-12` | `1.1e-14`; on P3 `6.7e-15` |
| M2; M3 | `1e-10` | `1.5e-11`; `8.8e-16` |
| B1b, speeds 0 and 2 | `2e-2` | `8.51e-3`, `8.50e-3` |
| Z1, R1, R2, R3, V1, D1, D2 | exact | met |
| N1; the two cuts apart | `1e-12`; `> 1e-4` | `4.4e-16`; `1.7e-2` |
| N2; by the numbers | `1e-12` | `6.7e-16`; `d (1 - h/3)` and `d (1 - h/6)` |
| N3 velocity, pressure, worse of two orders; without D3 | `1e-12`; `> 1e-7` | `8.4e-15`, `6.3e-14`; `1.2e-5` |
| N4 volumes, run | equal hash | equal, equal |
| K at 1 and 0 rad/s | equal bits | equal |
| K0 velocity, pressure | `1e-12` | 0, 0 |
| X0 | pass | pass (84 test programs, 909 tests passed, none failed; 110 ignored records not run) |

**After the registered run** two things changed, both found by the checks of form. A mutation patch of F-250 needs the text of one line of
`rcfd-mesh/src/sliding.rs` that the code had rewritten; the line has its old text again and calls the same function. In the table of checks
the row "Z1, R1 to D2" named "as ADR 1294" as its kind, which the report script does not know; it is now two rows with the kinds
of ADR 1294. No check, limit or number changed. Both test files and all of X0 then ran again on the committed code, with the same values.

**Mutations**, on a copy with a build folder of its own; the unmutated copy passed.

| Mutation | Caught by |
| --- | --- |
| MN1 the case without D3 (committed) | I (`1.2e-5`), I1 and I2, T1, I3, K0 |
| MN2 the cut by the numbers | N3 order 2 (`9.5e-7`), K0; not by the rows I |
| MN3 without `rounded_symmetry` | I, I1 and I2 (`1.2e-5`), N3, K0 |
| MN4 one diagonal by the order in the loop | N1 (`3.2e-2`), N2, M1 (`4.8e-4`), I |
| MN5 `rounded_symmetry` left on at zero displacement | Z1 |
| MN6 the cut not passed to the step without turning | K0 |
| MN7 the default cut turned to `Mean` | N1 (the cuts no longer differ), N2, N4 |

**ADR 1294 is corrected** by the probe above: its amendment 2, point 2, and the note of the lead that rests on it name the cut of the swept quad
as the cause of the miss. It is a cause of dependence on the numbering, but the import row missed because of the symmetry planes. A pointer
is added at the end of ADR 1294.

**Held for the lead.** `sliding_deforming_case_f1044.rs`: the ignored test `i1_i2_with_an_axial_wave_known_miss` now passes, and its name and
reason ("the swept volumes depend on the numbering") are wrong. Options: (a) drop `#[ignore]` and rename it (recommended); (b) delete it, since
`i_the_imported_mesh_with_an_axial_wave` has its P3 rows; (c) leave it. Not done, because the brief names only the edit of D4.

**Existing test edited**, as the brief names: one line in `library_on` of `sliding_deforming_case_f1044.rs`, commit 80709cca1.

**Not covered**: as registered. The Studio was not touched, so its tests were not run.

Size (agent): done; 0; 1; 1; 350000 (the bytes estimated, not counted)

### For the lead: roadmap entries

> status: done

> ADR 1297, 2026-12-22, done: with [dynamic_mesh.wall_displacement] a case no longer depends on how the mesh is numbered. With the axial wave first registered in ADR 1294 the generator case and its Gmsh import agree to 1.3e-14 in velocity and 1.4e-13 in pressure (limit 1e-12; before 1.2e-5), the axis along z or x; two random renumberings give the same run to 6.3e-14; the volume balance of every cell is 1.1e-14 or less. Every row of ADR 1294 and of ADR 1297 was met in one run without an amendment of a set-up or limit. The cause named in ADR 1294, the diagonal of the swept quad, was not the one that separated generator and import: the momentum equation dropped the non-orthogonal diffusion on a symmetry plane whenever the face normal was off its axis by a rounding unit. Both are opt-ins of the library (EdgeCut::Mean, PimpleSettings::rounded_symmetry, joined in DeformingRotorJoin::independent_of_numbering), which the case always takes; every other path keeps its bits. Keeping the interface flux (F-1251) is accepted on such a case and changes no bit.

> new: Symmetry planes and swept volumes that do not depend on the mesh numbering on every path (numbering-independent-defaults). Acceptance: Every limit not stated here is registered in the ADR before the run. Opt-ins for the steady and transient solvers and for plain sliding, periodic sliding, layering and smoothing meshes take a symmetry-plane coefficient below 1e-12 as zero (PimpleSettings::rounded_symmetry of ADR 1297, also in the steady solver) and the mean cut of ADR 1297 (EdgeCut::Mean). A tilted mesh between symmetry planes and a rotor with inclined edges, each against two random renumberings with random first corners of the face loops, give the same result within 1e-12 with the opt-in and differ without it. A list of the baseline hashes that a changed default would move goes to the maintainer; no default changes in the item.

The same entries are in `docs/roadmap/proposals/1297-F-1044.json`. The follow-up of ADR 1294, `swept-volume-point-numbering`, is met by this ADR
and need not be added.

## Note of the lead (2026-12-22): the test edits approved, F-1044 done

The maintainer approved both edits of `sliding_deforming_case_f1044.rs` on 2026-12-22 (decision 22): the line of D4 in `library_on`, and
option (a) for the test held above. `i1_i2_with_an_axial_wave_known_miss` is no longer ignored and is named `i1_i2_with_an_axial_wave`.
F-1044 is **done**: every row was met in the one registered run without an amendment. The follow-up `swept-volume-point-numbering` of
ADR 1294 is met here and is not entered.
