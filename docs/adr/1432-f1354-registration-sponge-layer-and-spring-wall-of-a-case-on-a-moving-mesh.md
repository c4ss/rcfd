# ADR 1432: F-1354 registration: the sponge layer and the mass-spring-damper wall of a case on a moving mesh

Status: **REGISTERED 2026-12-24, written before any code of F-1354 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Brief: `docs/adr/briefs/f1354-acoustic-keys-moving-mesh.md`. Rules: `docs/process/agent-rules.md`, version 7. Deps: F-330 (ADR 1429), F-341 (ADR 0265), F-407 (ADR 0344), F-332 (ADR 0243). Written by Claude Opus 5.6 (`claude-opus-5-6`). Branch `f1354-acoustic-keys-moving-mesh` from 3da5f55b7, scratch folder `E:/projects/cfd/w49i-work/f1354-scratch`.

Size (agent): done; 0; 1; 0; 174420

Acceptance (the follow-up of ADR 1429): "a case with [dynamic_mesh] selects the frame of its sponge layer (attached to the mesh, as in ADR 0265); the moving-mesh tube check of ADR 0265 runs from a case file within that ADR's limits; the mass-spring-damper wall is either built on a moving mesh and checked against its fixed-mesh result under a rigid motion or stays a located error; a case without the new keys keeps hash, text and results; every limit not stated here is registered in the ADR before the run."

## What is there (read, not run)

- The library has the frames `AttachedToMesh` (ADR 0265) and `AttachedWithLabMemory` (ADR 0344) and refuses a sponge in its default frame. A case refuses a sponge and a spring wall with `[dynamic_mesh]` (ADR 1429 D6).
- `step_ale` refuses a mass-spring-damper wall. Tests that are not edited hold this (`w6_refusals` of `msd_wall_f332.rs`) and the located errors of the case (`v_located_errors_from_the_settings` of `acoustic_boundary_keys_f330.rs`). So both features are opt-in by a new key and a new library setting.

## Derivation: the wall on a moving face

- **DR1.** The mechanism (spring, damper) is fixed to the face, which moves with the prescribed velocity `w` of the mesh. Let `xi` and `v` be the displacement and the velocity of the plate relative to the face along the outward normal `n`. Newton's law for the plate in the lab frame is `m (dv/dt + n . dw/dt) + r v + k xi = p_face - p`, `d xi/dt = v`. The gas at the plate has the normal velocity `w_n + v`.
- **DR2, the face state.** The gas seen from the face has the velocity `u - w_n n`. The relations of ADR 0243 DR2 are Galilean invariant, so the face state is that of the static wall for this velocity and `(xi, v)`, shifted back by `w_n n`, as ADR 0207 M3 does for the characteristic conditions. The flux is the one `step_ale` already has for a given face state. With `m = k = 0` this is the impedance boundary on a moving face.
- **DR3, the inertia of the frame.** `step_ale` moves the mesh with one velocity per step. The velocity of the face jumps between two steps, and the plate does not follow the jump: at the start of a step `v` changes by `-n . (w_new - w_old)`, with `w` the velocity of the face centre. In between the frame has no acceleration and the equations of ADR 0243 hold. So the displacement of the plate in the lab is exact at the end of each step, and a plate without spring, damper and gas stays where it is, to rounding. The vector difference gives the part of the acceleration along `n` also where the face turns.
  Before the first moving step there is no `w_old`: the plate starts with the velocity of its face.
- **DR4, the stages.** Within a step `(xi, v)` advance with the stage weights of the conserved state, as in `step`. The step limit of ADR 0243 DR5 has no mesh velocity in it and stays.
- **DR5, what is neglected.** In a face that turns with the rate `W` the plate feels `m W^2 xi`; it is small against `k xi` when `W` is far below the resonance. As before, the displacement is small against the cell.

## Design

- **D1. Library.** `compressible_bc::MsdWallFrame { StaticMesh (default), AttachedToMesh }` and `CompressibleSolver::set_msd_wall_frame`. In the default `step_ale` refuses a wall as before. Attached, `step_ale` takes the sponged ALE step of ADR 0265, whose stage gains the wall; it runs with a sponge, a wall or both, and a sponge still needs its own frame. `max_dt_moving` is not above `msd_dt_limit`. `replace_mesh` refuses a wall and a sponge as before. A `step` after a `step_ale` applies DR3 with a face at rest.
- **D2. Keys.** `boundaries.<patch>.sponge_frame` = `static` (default) | `mesh` | `mesh_lab_memory`, the three frames of the library; `boundaries.<patch>.wall_frame` = `static` (default) | `mesh`. Both have `hash_omit_default` and `write_omit_default`. With `[dynamic_mesh]` and the default the errors of ADR 1429 stay, at the same keys, and their text names the new key.
- **D3. Located errors.** A frame without the sponge or without the wall it belongs to; two frames among the sponge layers of a case; a frame `mesh` or `mesh_lab_memory` with `dynamic_mesh.deformation` = `layering` or `remeshing`, because those replace the mesh (ADR 0265 DR7). Without `[dynamic_mesh]` a frame is accepted and changes nothing.
- **D4.** The rates of a layer are those of the mesh at the start; the reference state is a state of the lab, as in ADR 0265 DR1.

Offering `mesh_lab_memory` is more than the acceptance asks. It is taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation): ADR 0344 recommends it for a matched layer on a mesh that moves along the layer.

## Set-ups

Common: gamma 1.4, density 1, pressure 1/1.4, so `c = rho c = 1`; solver defaults.

- **G** (library). 120 x 1 cells on length 1.2, a pulse of width 0.1 and amplitude `1e-3 p0` at 0.6 running right; `xmin` fixed ambient; `xmax` a wall with `r = 0.5`, `m = 0.1`, `k = 5`. Run A: mesh and gas at rest, `step`. Run B: mesh and gas move with `V = (0.2, 0.1, 0)`, `step_ale`. The same steps in both, the smaller of the two `max_dt`, to t = 1.5. Compared at the end: density, velocity less `V`, pressure in units of 1, `xi`, `v`. With Euler (first order in space), RK2, RK3, each without and with a plain sponge of 0.3 in front of `xmin`, whose reference moves with `V` in B.
- **F** (library). 24 x 1 cells on length 1.2; both ends walls with `m = 1e12`, no spring and damper; the whole mesh moves by `X(t) = 0.05 (1 - cos 4t)`; gas at rest; 200 steps of 5e-3. Expected `xi = -n_x (X(t_n) - t_n X(t_1)/t_1)` after every step.
- **T** (ADR 0265 T0), from a case: 240 x 1 cells on 1.2, all points moving with -0.2 (`deformation = "rigid"`), the pulse of width 0.04 at 0.5, the layer 0.2 in front of `xmax`, `R0 = 1e-6`, to t = 1.6. `Simulation` cannot step two runs together, so as in ADR 1429 the measure is the plain one: the cell nearest 0.7174 at the start, `R` = the largest `|p - p0|` after t = 0.45 over the largest before. The pulse has passed at 0.35 with five widths; the earliest reflection of the layer front arrives at 0.52, that of the end has passed at 1.43.
- **H**, a shaken wall, from a case: 600 x 1 cells on length 3, gas at rest, `xmin` `nonreflecting` with `reflection_value` 0; `xmax` wall M of ADR 0243 (`r = 0.5`, `m = 1/pi`, `k = 16 pi`), moved by `X(t) = (A/omega)(1 - cos(omega t))`, `omega = 4 pi`, `A = 1e-5`, with `deformation = "smoothing"` and `xmin` fixed. Closed form, linear acoustics: the plate radiates `p' = -u` to the left, and DR1 gives `u/W = Z_s/(Z_s + i omega m + 1)` with `Z_s = r + k/(i omega)` = `0.5 - 4i`: `u/W = (0.5 - 4i)/1.5`, magnitude 2.6874, phase -1.446441 rad.
  Measurement: cells at 0.1 to 0.6 from the wall, t from 4 to 5, least-squares amplitude of `e^(i omega t)` per cell, moved to the wall with `e^(i omega s)`, averaged. The transient has fallen to `e^(-2.356 x 3.4)` = 3e-4; a wave from the far end arrives after t = 5.4.
- **Q**, from a case: set-up Zf of ADR 1429 (wall M at its resonance, 1600 cells on length 8), with mesh and gas moving at 0.1, `xmin` fixed at the moving ambient state, `time_step = "mesh_speed"`; and the same at rest.

## Checks

`crates/rcfd-fv/tests/msd_wall_moving_f1354.rs` (rows G, F, B, R) and `crates/rcfd-api/tests/acoustic_keys_moving_mesh_f1354.rs` (the others). Each is run once.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| T1, T2, T3 set-up T: matched before `nonreflecting` with 0; matched before `pressure_outlet`; plain before `pressure_outlet`; frame `mesh`: `R` | `<= 1e-2` each | acceptance; ADR 0265 T0 | 1e-6 (0265: 9.6e-7) | 1e4 | code verification |
| T4 as T2 with `mesh_lab_memory` | `<= 1e-2` | as T1 | 1e-6 | 1e4 | code verification |
| T0 no sponge, `pressure_outlet`: time integral of `p - p0` after 0.45 over that before | size `>= 0.9` | negative control; ADR 0265 NCr2 | 0.9995 | 1.1 | code verification (negative control) |
| G six runs | `<= 1e-12` | [tolerances.md](../process/tolerances.md), same discrete problem by two routes, only rounding (acceptance: "checked against its fixed-mesh result under a rigid motion") | 2e-13 (rounding of a point over a step) | 5 | code verification |
| G0 as G, RK3, with a plain sponge at rest in the lab in B | `>= 1e-9` | negative control of G | 1e-2 | 1e7 | code verification (negative control) |
| F both walls, every step | `<= 1e-12` | the same row; DR3 is exact | 1e-14 | 100 | code verification |
| H magnitude; phase | `<= 2e-2`; `<= 2e-2` rad | ADR 0243 M2 (2 percent, phase read as there) | 3e-3; 6e-3 | 7; 3 | code verification |
| H0 H against the form without the inertia of the frame, `u/W = (Z_s + i omega m)/(Z_s + i omega m + 1)` = 1/3: magnitude | `>= 0.5` | negative control of H (closed forms differ by a factor 8) | 7 | 14 | code verification (negative control) |
| Q moving run against the closed form of ADR 0243: magnitude; phase | `<= 2e-2`; `<= 2e-2` rad | ADR 0243 M2 | 7e-5; 5e-3 | 285; 4 | code verification |
| Q2 moving run against the run at rest: the same | `<= 1e-3`; `<= 1e-3` rad | tolerances.md, closed form of the continuum (the first step of the two runs differs, so not only rounding) | 1e-5 | 100 | code verification |
| B1 `step_ale` with a wall and a sponge of rate 0 against the wall alone; a wall with `m = k = 0`, `r = 3` against `CompBc::Impedance`, both with and without a working sponge; deforming mesh, three schemes, 100 steps | bit for bit | rule 3; DR2 | equal | exact | code verification |
| B2 `step_ale` with a wall on a mesh that does not move against `step`, RK3, 200 steps | `<= 1e-12` | two routes, only rounding | 1e-14 | 100 | code verification |
| B3 `max_dt_moving` with a stiff wall | the wall's limit exactly, below the CFL step | DR4 | equal | exact | code verification |
| R the refusals: default frame; sponge in its default frame beside an attached wall; `replace_mesh`; a step above the wall's limit; another topology; state unchanged after each | refused | D1 | refused | exact | code verification |
| W the case against the library set up by hand, 40 x 20 cells, a round pulse, 100 steps, rigid translation along and across the layer: matched with `mesh`, matched with `mesh_lab_memory`, wall with `mesh`, plain sponge and wall: largest difference of a conserved variable over its ambient scale | `<= 1e-12` | two routes, only rounding | 1e-15 | 1000 | code verification |
| W0 `mesh` against `mesh_lab_memory` in W | `>= 1e-9` | negative control of W | 1e-6 | 1000 | code verification (negative control) |
| V located errors of D3 at their keys; the defaults with `[dynamic_mesh]` at the keys of ADR 1429; good cases accepted | as stated | acceptance; D2, D3 | as stated | exact | code verification |
| K the two keys at their defaults: hash, TOML, JSON; at other values: hash differs, text reads back; `case_hashes_w48u` unedited | equal; as stated; pass | acceptance ("keeps hash, text and results") | as stated | exact | unchanged default output |
| X existing tests, unedited: `rcfd-fv` `--lib` and every file naming `CompressibleSolver`; `rcfd-api` `--lib`, the schema, hash, registry, compressible and moving-mesh files; `baseline_hashes`; `docs_site`; Studio inventory | 0 failed | rules 3, 7 | 0 | exact | unchanged default output |
| Z rustfmt, clippy with `-D warnings`, every tracked mutation patch with `git apply --check`, proposal check, `process_report.py --check` | clean; the last may name generated files | rules 7, 9 | clean | exact | code verification |

Q is a heavy record (ignored, run once) if it takes more than two minutes; G, H and W cover its path in the fast set.

### Mutations

- MU1 the jump of DR3 left out: F, H. Committed as `msd_wall_moving_f1354.mutation.patch`.
- MU2 the face state not shifted by `w_n` (DR2): G, B1.
- MU3 `(xi, v)` not advanced in the ALE step: G, H, Q.
- MU4 the wall's limit left out of `max_dt_moving`: B3.
- MU5 `sponge_frame = "mesh_lab_memory"` wired as `mesh`: W. Committed as `acoustic_keys_moving_mesh_f1354.mutation.patch`.
- MU6 the sign of the jump of DR3: F, H.
- MU7 `hash_omit_default` missing on `wall_frame`: K.

## Decision rule

**done** when every row is met in its one run and every mutation is caught; otherwise partial, the missed row an ignored `*_known_miss` record with its limit. If G, F or H misses for a reason in the derivation, the wall keeps its located error, its code is removed, and the item is judged on the sponge and that error, as the acceptance allows.

## Not covered

A wall on a face that turns (DR3 and DR5 are derived, not run), oblique waves on the moving wall, a layer fixed in space, layering and remeshing, a restart, three dimensions, measured cases. Matched layers on a rotating mesh are not matched (ADR 0265 L3); the key does not refuse them.

## Sources

The derivations of ADR 0207 (M3), 0243, 0265 and 0344, read in the repository; DR1 to DR5 are from Newton's law and linear acoustics. No vendor code or documentation was used.

## Open questions for the maintainer

None before the runs.

## Addendum 1 (2026-12-24): results

Machine: Windows, release build, two build jobs and two test threads. The rows of the two new test files ran once at dc43b0044; every row was met at the first run and there is no amendment. No row took more than two minutes, so none is ignored.

| Check | Limit | Measured | Met |
| --- | --- | --- | --- |
| T1, T2, T3 | `<= 1e-2` | `9.379e-7` each | yes |
| T4 `mesh_lab_memory` | `<= 1e-2` | `9.379e-7` | yes |
| T0 | `>= 0.9` | 0.99934 | yes |
| G six runs | `<= 1e-12` | `3.6e-14` to `2.11e-13` | yes |
| G0 | `>= 1e-9` | 0.173 | yes |
| F | `<= 1e-12` | `5.15e-14`, displacements up to 0.098 | yes |
| H magnitude; phase | `<= 2e-2`; `<= 2e-2` rad | `8.0e-4`; `1.21e-3` (2.68527, -1.445234 rad) | yes |
| H0 | `>= 0.5` | 7.06 | yes |
| Q magnitude; phase | `<= 2e-2`; `<= 2e-2` rad | `7.0e-5`; `5.02e-3` | yes |
| Q2 | `<= 1e-3`; `<= 1e-3` rad | `9.7e-8`; `4.1e-7` | yes |
| B1 | bit for bit | equal, 3 schemes and 3 pairs | yes |
| B2 | `<= 1e-12` | `6.2e-15` | yes |
| B3 | exact | `1.200e-4` s both, CFL step `1.999e-3` s | yes |
| R | refused, unchanged | as stated | yes |
| W four set-ups | `<= 1e-12` | `4.4e-15`, `3.6e-15`, 0, `1.9e-14` | yes |
| W0 | `>= 1e-9` | 0.122 | yes |
| V | as stated | 9 bad cases at their keys, 6 good cases accepted and started | yes |
| K | as stated | as stated; `case_hashes_w48u` unedited, passes | yes |
| X | 0 failed, no file edited | 0 failed: `rcfd-fv` 257 passed and 70 ignored (20 binaries), `rcfd-api` 526 and 44 (49), `rcfd-cli` `docs_site`, `tree_wiring_f259`, `layering_ale_f259` 6; Studio type check and unit tests 581 passed, 29 skipped. The ignored heavy records were not run. No existing test edited | yes |
| Z | clean | rustfmt, clippy, 547 patches with `git apply --check`, clean; the proposal check stops at `unknown-item`, because the roadmap has no F-1354 yet, and passes in a scratch clone whose base has the entry (the lead adds it and sets `base` to that commit); `process_report.py --check` names only `docs/adr/index.md` | yes |

**W is not a quiet set-up.** The mesh moves at 0.2 along the layer and the slip walls `ymin` and `ymax` move with it, so they push the gas like pistons: `|p/p0 - 1|` reaches 0.25 to 0.32 in all four runs, the ones without a matched layer included. The registration called it a round pulse and did not say this. It is a stronger set-up for the comparison of two routes, and it says nothing about the reflection or the stability of either frame; for these the source is ADR 0344. The size of W0 comes from the same waves. A print of that amplitude was added to the test after the first run; no limit uses it.

**One number of the T rows for four set-ups** is as in ADR 0265, where T0m, T0mr and T0pr agree to four digits: at normal incidence the forms solve the same equations, and `1e-6` is the attenuation of the layer.

**Mutations.** All seven are caught. MU1 (no jump): F, where the plate follows its face, and H, which then gives 1/3. MU2 (face state not shifted): G, B1, H by its phase, Q. MU3 (`xi`, `v` not advanced): G, B1, B2, F, H, Q. MU4 (no wall limit): B3. MU5 (`mesh_lab_memory` as `mesh`): W, 0.122. MU6 (sign of the jump): F, H by its phase. MU7 (`hash_omit_default` missing): only the `case_hashes_w48u` part of row K; the new test `k_...` passes with it, because the two cases it compares both carry the default. MU1 and MU5 are committed as patches. W compares two callers of one library, so it sees MU5 and not the mutations of `rcfd-fv`.

**What is there now.** Keys `boundaries.<patch>.sponge_frame` (`static`, `mesh`, `mesh_lab_memory`) and `boundaries.<patch>.wall_frame` (`static`, `mesh`); `MsdWallFrame`, `set_msd_wall_frame`, `msd_wall_frame`; the wall in the ALE step, and its limit in `max_dt_moving`. The errors of ADR 1429 D6 stay where the keys are not written.

Additive golden edit: `apps/studio-web/capabilities/inventory.json` (and `docs/studio-coverage.md`, written from it) has two rows of this item. The regeneration also added a third, `cli:rcfd-mcp --runner-max-cells`, an option of F-1359 that the base had without its row; no row is changed or removed.

**Verdict by the rule**: done.

### Open questions for the maintainer

None.

### For the lead: roadmap entries

Proposed status: done.

> ADR 1432, 2026-12-24, done: every row met at its first run. Built: boundaries.*.sponge_frame (static, mesh, mesh_lab_memory) and boundaries.*.wall_frame (static, mesh), both outside hash and text at their default static, where the errors of ADR 1429 stay; the mass-spring-damper wall in step_ale (MsdWallFrame), relative to its face and with the acceleration of the face. From case files: the moving tube of ADR 0265 reflects 9.4e-7 (limit 1e-2) in four set-ups; the sound of a wall shaken at its resonance is within 8.0e-4 and 1.2e-3 rad of linear theory; the resonance on a mesh moving with the gas is within 1e-7 of the run at rest. Wall under a uniform motion against the fixed mesh 2.2e-13, three schemes, with and without a sponge. Not with layering or remeshing; a wall on a turning face and oblique waves on a moving wall are not checked. Seven mutations caught. Studio inventory: 2 rows of this item.
