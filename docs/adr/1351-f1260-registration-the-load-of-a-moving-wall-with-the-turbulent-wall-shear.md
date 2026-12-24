# ADR 1351: F-1260 registration: the load of a moving wall with the turbulent wall shear

Status: **REGISTERED 2026-12-22, written before any code of F-1260 and before any run.** Results go in addenda at the end; nothing above them is
changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief
`docs/adr/briefs/f1260-turbulent-wall-load.md` ([the brief](briefs/f1260-turbulent-wall-load.md)) under
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1260-turbulent-wall-load` at be2bcb4f1. Scratch folder
`E:/projects/cfd/w49i-work/f1260-turbulent-wall-load-scratch`.

Size (agent): partial; 0; 0; 1; 150000

(Expected partial: the refusals cannot be lifted without an edit of an existing test, see "Held".)

## Why

[ADR 1295](1295-f1048-registration-sst-on-the-deforming-mesh-and-rotor.md) D5 refuses k-omega SST with a six-DOF body and with a solved motion, because the load of `MovingMesh` takes the
molecular viscosity and the body would miss the turbulent wall shear. The sliding rotor has taken the face viscosity of the momentum equation since
[ADR 1273](1273-f1046-registration-sst-on-the-sliding-mesh.md) D7, and so do the reports of a turbulent run (ADR 0164, ADR 0166).

## What was read

`motion_mesh.rs`, `fsi.rs`, `motion_coupling.rs`, `sixdof.rs`, `pimple/closure.rs` and `pimple/moving.rs` of rcfd-fv; `dynmesh.rs`, `sim/dynmesh_turb.rs`, `sim/sliding_turb.rs`, the step and
the reports in `sim.rs`, `turb.rs` of rcfd-api; ADR 1273, 1283, 1295, 1309, 1313; the tests that name a dynamic mesh with a turbulence model. Nothing was built or run.

Two places evaluate the load, not one: `MovingMesh::load` for the explicit step, and a closure inside `fsi::strong_step_motion` for the strong coupling.
Both state `nu_face: None`.

The strong coupling has a second gap. It takes the flow step from the start of the step again in every iteration and puts back velocity, pressure, flux and
mesh, but neither the state of a lent turbulence model nor the face viscosity. With SST, k and omega would advance once per iteration instead of once per step.
`motion_coupling::step_implicit` does this right for the sliding rotor (ADR 1283).

## Design

- **D1. The load.** `MovingMesh::load` and the load of `strong_step_motion` take `s.nu_face` when it is set, else the molecular value, as `SlidingJoin::load`.
- **D2. The strong coupling keeps the turbulence state.** Before the first iteration the closure saves its state and the face viscosity is kept; every further
  iteration, and a failed step, put both back, as `motion_coupling` does. Without a closure this does nothing. A model that cannot keep its state is
  refused before anything is touched.
- **D3. The refusals of ADR 1295 D5** for a six-DOF body and a solved motion are lifted in `Simulation::set_dynamic_mesh_of`. Layering, remeshing, BDF2 and the other models stay refused.
- **D4. Not an opt-in.** The acceptance asks for the face viscosity whenever one is set, and no run that exists today changes, see below.

**The case file.** ADR 1309 D1 has a refusal of its own at `dynamic_mesh.enabled`, with a registry condition and tests. The acceptance names ADR 1295 D5 alone, so that one stays; lifting it is proposed as a
follow-up.

### With the wall-velocity option of F-1271

The two choices are independent. `solver.wall_loads.stress` ([ADR 1313](1313-f1271-registration-the-wall-velocity-stress-in-loads-reports-and-wall-files.md)) chooses the velocity gradient along the
wall, `q` in `-rho nu (s + n (n . s) + q)`; this item chooses the `nu` that multiplies the whole bracket. `WallLoad` holds both, and the reports already combine them. With both, `q` is multiplied by the
face viscosity of the wall face, which with a wall function is the value that gives the modelled shear from `s`. Whether that is the right factor for `q` is a question of the model
and not of this item; load and report do the same, which rows L1 and L2 check.

### Which existing results change

| run | change |
|---|---|
| laminar, six-DOF or solved motion, explicit or strong | none: no face viscosity is set, the same calls with the same numbers |
| SST with a prescribed motion (the only SST runs on a dynamic mesh today) | none: a prescribed motion asks for no load |
| SST with a six-DOF body or a solved motion | was refused in the library call and in the case file |
| rheology, temperature-dependent viscosity, a user viscosity | refused with a dynamic mesh, or set in the steady solver only |
| the sliding rotor; its solved motion | none: other code |
| library callers that set `PimpleSolver::nu_face` by hand and use `MovingMesh` or `strong_step` | **the load changes** to the one of that viscosity. No tracked source or test does this |

### The first step

Before the first step no face viscosity is set, so an explicit first step holds the molecular load, as on the sliding rotor since ADR 1273. The report at `t = 0` does the same. For a flow at
rest the load is zero either way. For a run that starts from a moving flow the first step misses the turbulent part. Not changed here.

## Held: one existing test

`crates/rcfd-api/tests/sst_dynamic_mesh_f1048.rs`, `e_refusals_of_the_call`: the rows "six-DOF" (lines 205 to 214) and "a solved motion" (215 to 232) ask for the refusals that the
acceptance of this item lifts. With D3 both calls succeed and the test fails. Options:

1. **Remove the two rows. Recommended**: the acceptance prescribes the change, and the new tests run both cases.
2. Keep the refusals: D1 and D2 stay in the library, and the item stays partial.

D1 and D2 with their tests are on this branch. D3 with the rows L, C and N below is on the local branch `f1260-lift-refusals` on top of it, and comes back when the answer is there.

The follow-up for the case file needs edits too: `sst_dynamic_mesh_case_f1259.rs`, rows "a six-DOF body" and "a solved region motion" of `refused()` (lines 238 to 242), which P3 and P5 use; the condition
`dm_turbulence` of `feature_registry.json`; and the schema text of `dynamic_mesh`.

## Checks

On this branch, `crates/rcfd-fv/tests/moving_wall_face_viscosity_f1260.rs`: a channel of 8 x 6 cells, its lower wall moving along itself under the shear on it, a face viscosity that differs from face to
face.

| id / check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| A1 `MovingMesh::load` with a face viscosity set, against `patch_force_moment_face_viscosity`; without one, against `patch_force_moment` | equal bits, both | equality (`docs/process/tolerances.md`, unchanged output; ADR 1273 D7) | equal | none | code verification |
| A2 the load that `strong_step_motion` holds in a step of one iteration, against the same two | equal bits, both | as A1 | equal | none | code verification |
| AN control of A1 and A2: the two loads differ | relative `>= 1e-2` | negative control of A1 | about 1, the viscosity is 2 to 4 times the molecular one | 100 | code verification |
| A3 a closure whose viscosity depends on its number of sweeps: after a strong step of more than one iteration its state, the solver's face viscosity and the flow are those of one step taken with the converged motion | equal bits | equality: the last iteration is that step | equal | none | code verification |
| A4 a strong step that fails in its second iteration leaves face viscosity, closure and flow as they were | equal bits | contract of `strong_step` | equal | none | code verification |
| A5 a closure that cannot save its state | refused, nothing changed | D2 | refused | none | code verification |
| X existing tests unedited: rcfd-fv `strong_fsi_f251`, `added_mass_f351`, `region_dof_f1064`, `ale_flows`, `cosim_f361`; rcfd-turb `sst_deforming_f1048`; rcfd-api `motion_mesh_bits_f1065`, `region_motion_f1070`, `strong_coupling_case_f350`, `strong_coupling_force_floor_f437`, `wall_pressure_case_f358`, `wall_velocity_consumers_f1271`, `wall_loads_key_f1271`, `sliding_sst_f1046`, `sst_dynamic_mesh_case_f1259`, `sst_dynamic_mesh_f1048`, `baseline_hashes` | 0 failed; on the held branch the last but one fails in the two rows above and nowhere else | equality with their recorded values | 0 failed | none | unchanged default output |

On the held branch, `crates/rcfd-api/tests/moving_wall_turbulent_load_f1260.rs`, k-omega SST, six steps each. "Held" is the load the step was advanced under: for a six-DOF body from its change of
speed, for a solved motion the recorded `DofState::fluid_load`. With explicit coupling it is compared with the report at the end of the step before, with strong coupling with the report at the end of the
same step.

| id / check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| L1 six-DOF body turning about its axis: the inner wall of the ring `1 <= r <= 2`, 48 x 12 cells; moment; explicit and strong; the two values of `solver.wall_loads.stress` | relative `1e-8`, each | acceptance | explicit 1e-12; strong 1e-9 (its tolerance is set to 1e-10) | 1e4; 10 | code verification |
| L2 the same ring as a solved rotation | relative `1e-8`, each | acceptance | as L1 | 1e4; 10 | code verification |
| L3 six-DOF body translating: both walls of the channel of ADR 1295 A, 40 x 16 cells, along the flow; the sum of the two force reports; explicit and strong | relative `1e-8`, each | acceptance | as L1 | 1e4; 10 | code verification |
| L4 a solved translation of the lower wall of that channel along (0.6, 0.8, 0) with smoothing, so pressure and shear both count; explicit and strong | relative `1e-8`, each | acceptance | explicit 1e-12; strong 1e-9 | 1e4; 10 | code verification |
| N control of L1 to L4: the held load against the report with the molecular viscosity (`total_molecular`) | relative `>= 1e-2`, L1 to L3; recorded for L4 | negative control of the rows above; ADR 1273 L1 | above 0.1; for L4 the pressure may rule | 10 | code verification |
| C strong coupling with a cap of 40 on L1 and L3 | every step converged, more than one iteration in some step | the row A3 on a real model | 3 to 8 iterations | none | code verification |
| E layering and the other models | still refused | D3 | refused | none | code verification |

**Mutations**, on a copy with a target folder of its own: MA `MovingMesh::load` without the face viscosity (A1; committed for the fv test); MB the load of the strong coupling without it (A2); MC the closure is not put back between iterations
(A3); MD the face viscosity is not put back after a failure (A4). On the held branch: MA (L1 to L4 explicit; committed for the api test), MB (L1 to L4 strong).

## Decision rule

**Done** if D3 is on the branch, every row meets its limit in the one registered run and every mutation is caught. **Partial** if D3 stays held, or a limit is missed with a recorded number or met
only after an amendment.

## Not covered

The case file (follow-up); a solved rotating frame, whose load also states `nu_face: None` and which refuses a turbulence model; the wall of `[cosim]`; layering, remeshing and BDF2 with SST; the load of the
first step; comparison with a measured or published turbulent load.

## Open question for the maintainer

May the rows "six-DOF" and "a solved motion" leave `e_refusals_of_the_call`? Recommended: yes.

## Addendum 1 (2026-12-22, before any run): what "no existing run changes" rests on

The lead accepted the split into this branch and the held one, D2, and D4. The table "Which existing results change" and the sentence of D4 that no run that exists
today changes are **by reading** the sources and tests, not by measurement. They count as shown only when the suites of row X have run unedited; the addendum of the
registered run will say so, or name what changed.

## Amendment 1 (2026-12-22, before any run): one run with F-1291

The lead asks for one build of F-1260 and [F-1291](1354-f1291-registration-sst-with-a-solved-motion-or-a-body-from-the-case-file.md), on the branch `f1291-sst-solved-motion-case`, which contains this branch and the held one. Rows, limits and mutations are
unchanged. Row X gets one more expected failure there, because F-1291 lifts the refusal of the case file: `p3_p4_everything_else_stays_refused` of `sst_dynamic_mesh_case_f1259`, in the rows "a six-DOF body" and "a solved region
motion" and nowhere else. In a scratch copy with the three edits of ADR 1354 both files must pass.

## Addendum 2: results (2026-12-22)

The registered run and the unedited suites ran once, on 39fd82e47, release, 2 test threads. Build and clippy (`-D warnings`, rcfd-fv and rcfd-api) were clean at the first try.

| Row | Limit | Measured | Met |
| --- | --- | --- | --- |
| A1, A2 | equal bits | equal | yes |
| AN | `>= 1e-2` | 1.94, both | yes |
| A3 | equal bits | equal; 6 iterations, 5 sweeps against 5 | yes |
| A4, A5 | equal bits; refused | equal; refused | yes |
| L1 body that turns | `<= 1e-8` | explicit 2.8e-14, 2.3e-14; strong 3.5e-14, 4.3e-14 (`owner_cell`, `wall_velocity`) | yes |
| L2 solved rotation | `<= 1e-8` | explicit 2.2e-16, 2.2e-16; strong 1.1e-14, 6.0e-15 | yes |
| L3 body that translates | `<= 1e-8` | explicit 4.4e-16; strong 3.7e-11 | yes |
| L4 solved translation | `<= 1e-8` | explicit 6.7e-16; strong 3.5e-12 | yes |
| N | `>= 1e-2`; L4 recorded | L1, L2 1.37 to 1.38; L3 0.90, 0.94; L4 1.3e-4, 1.4e-4 | yes |
| C | converged, more than one iteration | at most 4 iterations; L4 at most 6 | yes |
| E | refused | refused | yes |
| X | 0 failed | 0 failed; `e_refusals_of_the_call` and `p3_p4_everything_else_stays_refused` fail in the four named rows and nowhere else | as registered |

**No existing run changes** (addendum 1): shown now for what the suites of row X cover. A caller that sets `PimpleSolver::nu_face` by hand and uses `MovingMesh` still gets the other load.

**Mutations**, in a scratch copy with the three edits of ADR 1354 and a target folder of its own, after a clean control there: MA caught by A1 and by L1 to L4 explicit; MB by A2 and by L1 to L4 strong; MC by A3; MD by A4. In that copy
both edited files pass.

**Verdict: partial** by the decision rule, because D3 stays held until the edits are answered. With them on the branch every other condition of "done" is met.

### For the lead: roadmap entries

> status: partial

> ADR 1351, 2026-12-22, partial until held test edits are answered: the load of a moving wall (MovingMesh::load and the strong coupling, fsi::strong_step_motion) takes the solver's face viscosity when one is set, as SlidingJoin::load does. In k-omega SST runs the load that moves a six-DOF body or a solved motion equals the moment and force reports of the same patches within 4e-14 (explicit) and 4e-11 (strong; limit 1e-8), also with solver.wall_loads.stress = wall_velocity, which chooses the velocity gradient and not the viscosity. The strong coupling now puts a lent turbulence state and the face viscosity back between its iterations and after a failed step. The refusal of ADR 1295 D5 for both is lifted in Simulation::set_dynamic_mesh_of; layering, remeshing, BDF2 and the other models stay refused. No existing run changes: the listed suites pass unedited but for the two refusals the item lifts. All four mutations caught.

> gap: The refusals are lifted only on the held branch: their removal breaks existing tests, crates/rcfd-api/tests/sst_dynamic_mesh_case_f1259.rs (two rows of P3) with its mutation patch, and sst_dynamic_mesh_f1048.rs (two rows of e_refusals_of_the_call); a scratch copy with the edits passes. Not checked: the load of an explicit first step, which has the molecular viscosity as on the sliding rotor; comparison with a measured load.

The same entries are in `docs/roadmap/proposals/1351-F-1260.json`. No follow-up.

## Note (2026-12-23): the approved edit is in

Approved by the maintainer's answer of 2026-12-23, item 20, and applied in 8caca5b87: the refusals go from two tests, and the mutation patch of F-1259 is refreshed. The tests pass and the mutation is caught. With the edit on the branch the decision rule gives **done**.
