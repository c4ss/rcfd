# ADR 1295: F-1048 registration: k-omega SST on the deforming mesh and on the turning rotor with deforming walls

Status: **REGISTERED 2026-12-22, written before any code of F-1048 and before any run of its checks.** Results go in addenda at the
end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief
`docs/adr/briefs/f1048-sst-on-deforming-mesh.md` ([the brief](briefs/f1048-sst-on-deforming-mesh.md)) under
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1048-sst-on-deforming-mesh` at 8f34c7433.
Scratch folder `E:/projects/cfd/w49i-work/f1048-sst-on-deforming-mesh-scratch`.

Size (agent): done; 0; 0; 1; 500000

## Why

k-omega SST runs on a sliding mesh ([ADR 1273](1273-f1046-registration-sst-on-the-sliding-mesh.md)). It is refused on a mesh that moves or
deforms, and on the rotor of [ADR 1290](1290-f1043-registration-sliding-rotor-with-deforming-walls.md) whose walls deform while it turns.

## What was read, and one probe

The brief, the rules; D7 of ADR 0931, G2 and G3 of ADR 0033; ADR 1273, 1286, 1290, 1291, 1292; `docs/process/tolerances.md`. Code:
`pimple/closure.rs`, `pimple/moving.rs`, `motion_mesh.rs`, `motion_mesh/deforming.rs`, `sst.rs`, `sst/moving.rs`, `wall.rs`; in rcfd-api
`dynmesh.rs`, `turb.rs`, `sim.rs`, `sim/sliding_turb.rs`; the tests `ale_gcl`, `sliding_deforming_f1043`, `sliding_sst_f1046`,
`sliding_bdf2_sst_f1047`, `f286_transient_sst`, `feature_registry_f1111`.

**Probe asked for by the brief.** In a scratch copy the refusal of `dynmesh.rs` (now at line 756, "a turbulence model") was lifted for
`k_omega_sst` and nothing else, and the existing tests that name a dynamic mesh or this model were run. Two fail, both on one row,
`dm_turbulence` of `crates/rcfd-api/tests/feature_registry_f1111.rs:112-118`: `z2_registry_fires_exactly_where_the_check_refuses` and
`z2b_every_condition_on_every_seed_of_its_feature`. The row asks that SST with `pimple` and a dynamic mesh is refused.
`s1_scope_of_transient_sst` of `f286_transient_sst.rs` still passes, since its case has a momentum source, which is refused at the same key.
**So the case-file part is held** (D6) and is a question for the maintainer.

By reading: `r1_refusals_by_name` of `sliding_deforming_f1043.rs` asks that `DeformingRotorJoin` refuses a closure and a set face viscosity. The
composed step therefore takes the model by an opt-in (D4).

## Design

**D1. The moving-mesh step takes the closure.** `step_ale_with_walls` calls `step_moving`, the place where the sliding step already lends a
model to the solver. Without a closure that is the same call as before. With one, the model moves to the new mesh and is swept at the
start of every outer iteration with `phi - m`. The model's equations are those of ADR 1273: the new volume on the new value, the old volume
on the old value and on the sources, the flux relative to the mesh.

**D2. Why the sources take the old volume here too.** For uniform `k` and `omega` the balance is
`V1 q1 - V0 q0 - dt q1 sum m = V0 (q1 - q0)` by the volume balance `V1 - V0 = dt sum m`; with sources over `V0` the volume drops out, and the step is that
of the mesh at rest. Over `V1` it would differ by `V1/V0`. The volumes of a turning rotor do not change, so ADR 1273 could not see this in its
free stream; the expanding mesh does.

**D3. Wall distance: renewed every step.** `move_to` recomputes the exact distance to the wall faces of the new mesh, as ADR 1273 D3 does, and
the wall value of omega where the height of the wall cells changed. A frozen distance would save the search and be wrong by the wall's
displacement. The search costs cells times wall triangles with a box test. Both sides are recorded as numbers (row FZ).

**D4. The composed step.** `DeformingRotorJoin::set_turbulence_closure(true)` lets the step run with a closure. Off by default, with today's
refusal. A face viscosity without a closure stays refused with the opt-in on: nobody would renew it.

**D5. By name.**

| With SST | Decision |
| --- | --- |
| prescribed motion, rigid or smoothing, `piso` or `pimple` | supported; F, C, A |
| rotor that turns and deforms, only turns, only deforms | supported by D4; FC, B, Z |
| wall treatments `automatic` and `low_re` | supported; C, A |
| the kept interface flux (F-1251) | supported through the inner join; K |
| BDF2 | refused by `step_ale_with_walls` when a closure is lent. With `V0 != V00` the three-level balance of a uniform field does not reduce to that of the mesh at rest, so the acceptance could not hold; the case tree refuses BDF2 with a dynamic mesh already. `DeformingRotorJoin` keeps its own refusal |
| six-DOF body, solved motion | refused: `MovingMesh::load` takes the molecular viscosity, so the body would miss the turbulent wall shear |
| layering, remeshing | refused: a layer event changes the cells, the model's fields are sized to them |
| sector and planar pairs with deforming walls | stay refused by `DeformingRotorJoin::new` (the smoothing) |
| other turbulence models | stay refused |

**D6. The case tree without an edited test.** `Simulation::set_dynamic_mesh_of(&moving)`: the simulation is built from an SST case with `pimple`, `moving` is
a laminar case with the `[dynamic_mesh]` table. Both are accepted today, `moving` has passed every other check of a dynamic mesh, and the two must be equal
outside `dynamic_mesh`, `turbulence`, the patches' turbulence keys and the algorithm. `moving` with `piso` asks for `n_outer = 1`, which is the same discrete step
(ADR 1273, Z). The call is refused after the first step. The step then lends the run's turbulence state as the sliding step does.
The refusal, the schema text and the feature registry are not touched.

**D7. Bits.** A run without a closure takes the same calls. Nothing is on by default.

## Set-ups

All with central convection, linear tolerances 1e-13 (1e-14 for k and omega) and implicit Euler unless said.

- **F (free stream)**: mesh of G2 (5 x 4 x 3, graded, 1 x 0.8 x 0.6), `u0 = (1, 0.5, -0.25)` on all six patches, `k0 = 1`, `omega0 = 2`, `nu = 1e-3`, 10 steps
  of 0.05, G2's four motions, `piso` and `pimple` with 3 outer iterations. The patch `xmin` is the model's wall, and the test sets zero gradient for k
  and omega on it after every move, else the wall value of omega would enter. *Checked for degeneracy:* omega falls by 7 %; `F1 = 1` to rounding,
  as `sqrt(k)/(beta* omega d) >= 3.8` at `d <= 1.45`; the expansion changes volumes by up to 73 %; `u0` is not aligned with any motion, so the relative flux
  is not zero.
- **FC (composed)**: the pair of ADR 0216 (144 x 8, 120 x 8), ADR 1290's wavy wall, angle `t + 0.3 sin 5t`, 60 steps of 0.01, `u0 = (1, 0.5, 0)` let through by the
  wall, six correctors. Volumes near the wall change by more than 10 %.
- **C (channel)**: length 4, height 1, inlet velocity 1, outlet pressure 0, walls above and below; linear upwind, `pimple` with 3 outer iterations,
  three correctors, `dt = 0.02`. CW: 40 x 16 uniform cells, `nu = 1e-4`, `automatic`. CL: 40 x 40 cells graded to the walls, `nu = 1e-3`, `low_re`. 600 steps
  at rest, then 100 steps with the interior points displaced by `(0.08, 0.02) sin^2(pi x/4) sin^2(pi y) sin(pi t)`, against 100 more steps at rest.
  *Checked for degeneracy:* the inlet flow is developing, so the wall shear is a result; in a periodic channel driven by a body force it would be
  fixed by the force and the row would say nothing. The displacement and its normal slope vanish on every boundary; the heights of the wall
  cells still change by about 1 %.
- **B (breathing cylinder)**: ADR 1290's B at speed 2 with SST, `k0 = 0.01`, `omega0 = 5`, `nu = 1e-3`, `automatic`, linear upwind, 480 steps of 1/800, `pimple` with 2 outer
  iterations, six correctors. The flow is radial, so k crosses the interface.
- **Z, K**: the pair of FC with ADR 1290's vortical field, `nu = 1e-3`. Z: speed 2, displacement zero, 10 steps. K: speed 0 at 0.0123 rad, displacement zero, the
  interface flux kept, 10 steps, against the joined mesh at rest.
- **A (case tree)**: a channel `box_2d` 40 x 16 as CW, 20 steps of 0.02 from an impulsive start. AG: walls and mesh translate with
  `V = (-0.6, 0)`, the inlet flow is `1 + V`; against the case at rest in the frame of the channel. `piso` and `pimple` (2 outer), `automatic` and
  `low_re`. AS: the same channel at rest whose lower wall moves up by `0.15 (1 - cos(pi t))` with `smoothing`, 50 steps. *Checked for
  degeneracy:* in AG the wall speed, the mesh flux and the flux relative to it are all non-zero and different.

## Checks

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| F1 | F, every step, all motions, both algorithms: `max abs(q - mean)/mean` for k, omega | `<= 1e-10` | acceptance | 1e-13 | 1e3 | code verification |
| F2 | F at the end: k, omega against the run at rest | `<= 1e-12` relative | acceptance | 1e-14 | 100 | code verification |
| F3 | F at the end against the closed form of D7 | `<= 5e-3` relative | implicit Euler at `dt = 0.05`: first-order error `beta omega0 dt` times the decay, 1e-3; the table's 1e-3 asks for a smaller step | 1e-3 | 5 | code verification |
| FC1 | FC, every step: as F1 | `<= 1e-10` | acceptance | 1e-13 | 1e3 | code verification |
| FC2 | FC at the end: as F2 | `<= 1e-12` relative | acceptance | 1e-13 | 10 | code verification |
| FC3 | FC, every step: the volume balance `V1 - V0 - dt sum m` over the cell volume | `<= 1e-12` | ADR 1290 G1 | 3e-14 | 30 | code verification |
| FC4 | FC at the end: the model's wall distance against `wall_distance` on the current mesh; and it differs from the first one by at least 0.01 | `<= 1e-12` m; `>= 0.01` m | tolerances row 2, rounding only; the wall moves by up to 0.1 | 1e-15; 0.05 | 1e3; 5 | code verification |
| C1 | CW and CL, every one of the 100 steps, both walls: the wall force against the run at rest at the same time | `<= 1e-2` relative | acceptance (handed to this registration): the wall-cell height changes by 1 %, and the shear by less, as the velocity there follows it | 4e-3 | 2.5 | code verification |
| C2 | the same, the shear of the worst wall face | `<= 3e-2` relative | the same, with the skewed cells beside a single face | 1e-2 | 3 | code verification |
| B1 | B, every step: the volume balance as FC3 | `<= 1e-12` | acceptance; ADR 1290 G1 | 3e-14 | 30 | code verification |
| B2 | B: all steps run; k, omega positive and finite; the largest `interface_k_balance` | `<= 1e-10` | ADR 1273 C1 | 1e-15 | 1e5 | code verification |
| B3 | B: the velocity against `a a'/r`, as ADR 1290 B1 | recorded | none | none | none | code verification |
| Z | Z: velocity, pressure, flux, k, omega against `SlidingJoin` with SST | equal bits | ADR 1290 Z1 | equal | exact | code verification |
| K | K: velocity, pressure, k, omega, nu_t | `<= 1e-12` relative | ADR 1292 Z | 5e-14 | 20 | code verification |
| AG | AG, four cases, at the end: velocity less V, pressure, k, omega, nu_t over the largest of each | `<= 1e-9` | ADR 0033 G3 | 1e-12 | 1e3 | code verification |
| AS | AS: all steps run; k, omega positive and finite; the wall distance as FC4, and changed by at least 0.1 m | `<= 1e-12` m; `>= 0.1` m | FC4; the wall moves 0.3 m | 1e-15; 0.25 | 1e3; 2.5 | code verification |
| FZ | AS with the distance renewed and frozen (MU4): the wall force of the moving wall, the largest nu_t; the time of one renewal in FC against that of a step | recorded | the brief | none | none | code verification |
| E | refusals of D5, each named: BDF2 in `step_ale_with_walls` with the solver unchanged; the opt-in with a face viscosity alone; the default of the opt-in; in the call of D6 six-DOF, a solved motion, layering, k-epsilon, a laminar run, cases that differ elsewhere, `piso` against two outer iterations, a run that has started | all refused | D4 to D6 | as stated | exact | code verification |
| X | unedited: `baseline_hashes`; `--lib` of rcfd-fv, rcfd-turb, rcfd-api; rcfd-fv `ale_gcl`, `ale_flows`, `mesh_smoothing`, `sliding_deforming_f1043`, `sliding_deforming_rest_f1043`, `sliding_keep_flux_f1251`; rcfd-turb `f286_transient_sst`, `sliding_bdf2_sst_f1047`; rcfd-api `dynamic_mesh`, `f286_transient_sst`, `f286_default_bits`, `motion_mesh_bits_f1065`, `sliding_sst_f1046`, `sliding_keep_flux_f1251`, `feature_registry_f1111`; `docs_site` | 0 failed | rules 3 and 7 | 0 failed | exact | unchanged default output |

One registered run of the two new files `crates/rcfd-turb/tests/sst_deforming_f1048.rs` and `crates/rcfd-api/tests/sst_dynamic_mesh_f1048.rs`. No row
compares with a measurement; the acceptance claims none.

### Mutations

In a copy with a build folder of its own.

- MU1 the sources take the volumes of the end of the step: F2 (expansion). Committed beside the turb test.
- MU2 the sweep gets the absolute flux: F1 or F2.
- MU3 `step_ale_with_walls` steps without the closure: F2.
- MU4 the wall distance is not renewed: FC4, AS.
- MU5 the case step does not lend the state: AG.
- MU6 the opt-in counts as always on: E, and the existing `r1_refusals_by_name`.

## Decision rule

Every row with a limit met in the one registered run and each mutation caught: **done**, with the case-file part named as held for the maintainer. A row
that misses is recorded with its limit and becomes an ignored `*_known_miss` test, and the item is **partial**.

## What is not covered

The case key (D6); the fluid load of a moving wall with SST; other models; BDF2; restart; roughness and laminar zones on a deforming
mesh; accuracy against a measured moving-wall flow; the wall value of omega while a wall cell's height changes fast, which is quasi-steady.

## Amendment 1 (2026-12-22, after the registered run, before the corrected run of the api file)

In the registered run on 8d384361b every row of `sst_deforming_f1048.rs` was met. **AG, AS and the api half of E did not start**: all three
tests stopped while reading the laminar case, which kept the turbulence role of its patches, and a laminar case may not have one.
No step was taken, so no number of these rows was seen.

Two corrections. The laminar cases of the tests leave out the turbulence settings of the patches. And the comparison of the two cases
(D6) now also leaves out `k_value`, `epsilon_value`, `omega_value` and `nutilde_value`: D6 says "the patches' turbulence keys", and the code only
left out those whose names start with `turbulence`, so it would have refused such a laminar case. The set-ups of AG and AS, the limits and
the solver code are unchanged.

## Amendment 2 (2026-12-22, after the corrected run, before the api file runs again)

On cb96886b9 AG and AS were met. E stopped at its fourth refusal, before the call under test: the test's helper sets the tolerance option
of SST on every model, and k-epsilon has no such option. The helper now sets it on SST runs only. The rows and the code are unchanged.
