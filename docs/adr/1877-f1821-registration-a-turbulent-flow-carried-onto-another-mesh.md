# ADR 1877: F-1821 registration: a turbulent flow carried onto another mesh

Status: **REGISTERED 2027-01-01, written before any code of F-1821 and before any run of its checks.** Amendment 1, written before the code, leaves `--restart-from` as it is and Spalart-Allmaras out. Results go in addenda at the end.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: [f1821-carry-turbulence](briefs/f1821-carry-turbulence.md). Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: the main branch.

Size (agent): partial; 0; 0; 0; 70000

## What happens today

Whoever checks a result on two meshes has the settled flow of the coarse one and cannot start the fine one from it. Read in the source, not run:

| Way | Turbulent run, file of another mesh |
| --- | --- |
| `--restart-from`, `[restart]` | refused: "the state of a turbulence model is not transferred between meshes" |
| `--interpolate-case` with `--interpolate-checkpoint` | refused: "turbulence runs are not supported yet" |
| either, Spalart-Allmaras | no file exists: the model hands over no state ([ADR 1383](1383-f1314-registration-checkpoint-and-restart-of-the-two-equation-turbulence-state.md)) |

Without turbulence both ways carry the velocity, the pressure and the temperature. For a laminar cavity that did not save iterations down to a residual tolerance (103 against 89, [ADR 0031](0031-wave19c-restart-chain.md)). So a gain is not certain here either, and it is what this record measures.

## Design

- **D1, both ways are opened, without a new key.** Covered: `k_epsilon` with its variants, `k_omega_sst`, `k_omega_wilcox` and `spalart_allmaras`. File and case have the same model, as on the same mesh. Any other model is refused in the words it has today.
- **D2, the point looked up.** A target cell looks in the old mesh at the point with its own distance from the wall. From the target centre that point is found by moving along the gradient of the old mesh's wall distance until the distances agree; the nearest old cell is then the source. On a flat wall the point is the centre itself. On a curved wall the two meshes have different chords, and the gap between them can be many times the first layer. Without walls, or where the old mesh lacks a wall patch of that name, the centre itself is used, and the report says so.
- **D3, the value.** The limited gradient of the method `gradient`, at that point, for every field. The limiter keeps each value between those of the source cell and its neighbours, so positive fields stay positive. omega is carried as omega times the square of the wall distance, which is constant in the viscous layer, and divided by the square of the target's own distance. With another `restart.method`, velocity, pressure and temperature go as that method carries them today, and only the fields of the model take the way of D2. The conservative shift of `--interpolate-mode conservative` is never applied to the fields of the model.
- **D4, what is formed anew.** nu_t, the wall values and the blending functions come from the model's first sweep, as in a fresh run. The mass fluxes come from the carried velocity, as today, and the first pressure solve corrects them.
- **D5, outside.** A cell is outside when the point of D2 lies beyond a boundary face of its source cell. It takes the limited value of that cell, so nothing grows with the distance. Counted and named, not refused.
- **D6, the report.** The reply of the restart has `carried`: the names of the fields, `outside` (cells), `outside_fraction`, `farthest` (metres beyond the old mesh), `wall_shift` (the largest move of D2) and `by_wall_distance`. Above **1 %** of the cells outside, one landing warning `carried_outside` with these numbers. It gives no advice.
- **D7, Spalart-Allmaras writes a file**, for steady runs: nuTilda, nu_t, the wall values and what its first sweep reads, so that the same mesh continues bit for bit. Runs in time of this model stay refused.

Unchanged: a restart on the same mesh, bit for bit; laminar transfers, bit for bit; every default. The temperature and the scalars of turbulent runs are not in these files on main. F-1796 and F-1798 put them there; once they are, they go through the same map. This record does not touch their keys.

## Existing tests that would change

The test `r1_what_is_refused_says_why` of `turbulent_restart_f1314.rs` fixes two refusals that this item is asked to lift. **Nothing of it is edited before the maintainer has approved it.**

- **E1**, row "another mesh": `restart_from` no longer returns an error. The exact loader still refuses, and K8 below keeps that half.
- **E2**, row "Spalart-Allmaras": a steady run of this model writes a file. K8 keeps the refusal for the run in time.

If E2 is not approved, D7 and the rows of Spalart-Allmaras fall away and are recorded as not done. If E1 is not approved, the item stops.

## Checks

New file `crates/rcfd-api/tests/carry_turbulence_f1821.rs`. Friction is the wall shear force. "Iterations" is the first iteration after which it stays within 0.5 % of the value at which the fine run itself settles, from the uniform start, at a change below 1e-6 per 100 iterations.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| K1 plane channel, periodic, wall layers, SST, mean velocity fixed, Re 2e4 on the height, 40 to 80 cells across: iterations carried over against uniform | at most 0.5 | the lead's task | 0.2 | 2.5 | acceptance |
| K2 round pipe, periodic, layers, SST, Re 2e4, 16 to 32 cells around: the same | at most 0.5 | the lead's task | 0.3 | 1.7 | acceptance |
| K3 channel with inlet and outlet, 20 heights long, SST: the same | at most 0.5 | the lead's task | 0.4 | 1.25 | acceptance |
| K4 both starts of K1 to K3 settle at the same friction | 0.1 % | the run's own tolerance | 0.01 % | 10 | acceptance |
| K5 omega = c/d2 on a flat wall with layers, 2 times finer: largest relative error | 1e-10 | exact by D3 | 1e-13 | 1000 | exactness |
| K6 pipe, a velocity linear in the wall distance, cells nearer to the wall than the gap between the chords and farther than the first old centre: mean relative error | 10 %, and at most a third of that of the map by position alone | D2 | 3 %, a tenth | 3 | accuracy |
| K7 k, omega, epsilon and nuTilda after carrying, all four models, K2's meshes, in both directions; then 20 iterations | all above 0 (nuTilda: not below 0), all finite | task | holds | none | property |
| K8 refusals: `mixing_length` and `smagorinsky`; another model in the file; a laminar file; the exact loader; Spalart-Allmaras in time | today's words | main | holds | none | property |
| K9 a target 25 % longer than the old mesh: `outside` is the number of cells whose centre is beyond it, and the warning is there; the same body: no warning | exact | D5 | holds | none | property |
| K10 steady Spalart-Allmaras on the same mesh: 3 iterations, file, 3 more against 6 | same bits | ADR 1383 | holds | none | exactness |
| K11 flux imbalance of the worst cell after the first iteration against before it, K1 | at most 5 % | task | 1 % | 5 | property |
| K12 `--interpolate-case` and `--restart-from` give the same fields of the model | same bits | D1 | holds | none | property |

Existing tests and stored values stay as they are, E1 and E2 excepted.

**Planted faults** (patch files beside the test): omega carried as it is, without the square of the distance: K5 must fail. The point of D2 replaced by the centre: K6 must fail.

**Decision rule.** Done when all rows hold. A missed K1, K2 or K3 makes the item partial, with its number in the record. No limit changes after a run. K3 has the least margin: with an inlet, the fine mesh must convect its own corrections through the whole length whatever the start.

Not covered: runs with moving meshes beyond what the laminar transfer allows, Reynolds stress and eddy-resolving models, and any statement about the time of a user's large case.

## For the lead: roadmap entries

- F-1821, "A turbulent flow carried onto another mesh": new; partial or done by the rule above.
- F-115, interpolation onto a new mesh: its entry may point here for turbulent runs. Its open parts stay open.

## Amendment 1 (2027-01-01, before any code)

The lead's answer to the registration. Where it differs from the text above, this holds.

- **One way, not two.** Only `--interpolate-case` with `--interpolate-checkpoint` is opened (D1), in the command line and in the service. `--restart-from` and `[restart]` keep their refusal and its words. After it the command line adds one line that names the other way, for a steady case. So E1 is not needed.
- **Spalart-Allmaras is left out**: D7, E2 and K10 fall away. Its restart file is an item of its own, if somebody asks. K7 has three models: `k_epsilon`, `k_omega_sst`, `k_omega_wilcox`.
- **No existing test is edited.** Searched over the whole repository: none expects "turbulence runs are not supported yet"; the one row with this method and a file of a turbulent run has a laminar case, which stays refused.
- K12 falls away. K8 takes `spalart_allmaras` and `smagorinsky` by the interpolation, with today's words, and the unchanged refusal of `--restart-from` with its new line.
- K11 also prints the imbalance after 10 iterations, without a limit.
- D3: velocity, pressure and temperature go with the gradient of `--interpolate-mode`, which is the same formula, at the point of D2. In a laminar run nothing changes.
- Scalars: the files hold none on main. F-1798 puts them there; the map is open for them, and whoever merges second adds the call.
- The model's fields come from a steady file or from a file of a run in time, as today without turbulence. The run that starts is steady, as today.

## Amendment 2 (2027-01-01, before any run)

- D4 gets one number more. A periodic run with `solver.bulk_velocity` has a driving acceleration, which the file of a turbulent run holds and which does not depend on the mesh. It is carried when both runs have the key. Without it the carried flow would lose its drive and have to find it again.
- The meshes of K3 are 60 x 24 and 120 x 48 cells.

## Amendment 3 (2027-01-01, before any run)

K11 is judged on the meshes of K3 and not of K1. In a developed channel the carried fluxes are balanced before the first pressure solve, so the share would be one rounding error over another. The limit stays. The pipe of K2 is printed.

## Amendment 4 (2027-01-01, after a first run of K1 and K2, limits unchanged)

The first run on the working machine, 8000 iterations each, with the map as designed above:

| | Uniform | Carried | Share |
| --- | --- | --- | --- |
| K1 | 1390 | 66 | 0.05 |
| K2 | 1017 | 2345 | 2.3, missed |

In K2 176 cells (10.6 %) were still outside, so the points had not moved. The slope of the wall distance came from the least-squares gradient of the method `gradient`. Along a curved wall the two neighbours of a layer's cell around the circumference lie several layers further in at the same wall distance, and they outvote the one neighbour across the layer: the slope is near 0 where it is 1. Every field carried with this gradient has the same fault.

- D2 and D3, turbulent runs only: in the gradient each neighbour has the weight one over the fourth power of its distance, and a point moves by the full missing distance, since a wall distance grows by 1 per metre.
- Laminar transfers and `restart.method = "gradient"` keep the gradient they have, bit for bit.
- K3's inlet has `turbulence_length = 0.07`, without which the case is refused.

No limit, mesh or criterion changes.

## Amendment 5 (2027-01-01, after the first run, before the run that judges)

In the first run the friction of K1 still wavered by 1e-4 of itself at 8000 iterations, from the uniform start, so the criterion "a change below 1e-6 per 100 iterations" may never be met. A run now ends at that change or at 8000 iterations. The value it settles at is the mean of its last 200 iterations, and a run that wavers by more than 0.1 % in them fails the check. The band of 0.5 % and all limits stay. The tests also print the friction along the way.

## Amendment 6 (2027-01-02, after the first hosted run, limits unchanged)

Run [53211254419](https://github.com/c4ss/rcfd/actions/runs/53211254419). K1 is met: 64 iterations carried over against 1402, ratio 0.046, the two ends 5.8e-6 apart. K2 and K3 have no result. Both stopped at the test's own criterion for a settled run, before the comparison:

- K2, the fine pipe from the uniform start: the friction swings slowly by more than 0.1 %. It was stopped after 2129 iterations, where the swing happened to have the same value as 100 iterations earlier.
- K3, the coarse channel: settled after about 100 iterations, so the last 200 of 204 still held the start.

The criterion of amendment 5 compares two single iterations, and a swing passes it by chance. It is replaced, for K1 to K3 alike: a run has settled when its last **500** iterations all lie within 0.1 % of their mean, and that mean is the value. After 8000 iterations without that the check fails. The band of 0.5 %, the ratio of 0.5 and the 0.1 % of K4 stay. K1 is judged again with it.
