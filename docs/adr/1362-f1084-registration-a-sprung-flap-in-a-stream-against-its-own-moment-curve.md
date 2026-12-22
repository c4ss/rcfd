# ADR 1362: F-1084 registration: a sprung flap in a stream against the solver's own moment curve

Status: **REGISTERED 2026-12-22, written before any code of F-1084 and before any run.** Results go in addenda at the end; nothing above them is
changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief
`docs/adr/briefs/f1084-sprung-flap.md` ([the brief](briefs/f1084-sprung-flap.md)) under
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1084-sprung-flap` at be2bcb4f1. Scratch folder
`E:/projects/cfd/w49i-work/f1084-sprung-flap-scratch`.

Size (agent): done; 0; 1; 1; 200000

## What this shows, and what it does not

The reference is the flow solver's own moment curve, on the same meshes. The checks show that **the coupling is consistent**: the solved motion comes to rest where its spring and the moment of the fixed flap balance, and leaves zero
when the spring is softer than the slope of that moment. They do **not** show that the moment is right. An error that the fixed and the moving flap share, for example in the wall force, passes E1 and D1. There is no comparison with a
measurement or a published value. The mesh and time-step rows say how far the numbers themselves are from converged.

## What was read

ADR 0941 D10, 1258 and 1260; `motion_mesh.rs`, `smoothing.rs` and `region_dof.rs` of rcfd-fv; `dynmesh.rs`, `motions.rs`, `motion_history.rs` and `motion_outcomes.rs` of rcfd-api; `region_motion_f1070.rs`. Nothing was built or run. Three facts from the sources shape the set-up:

- The smoothed displacement is solved from the initial mesh in every step, so a mesh depends on its angle alone and not on its path. A fixed and a moving flap at the same angle have the same mesh.
- The pose of a solved rotation is its angle less its angle at `t = 0`: the mesh as given is the flap at the **initial** angle. All runs therefore start at angle 0 with the flap along the stream. The spring's rest angle sets the
  equilibrium, and a small initial speed is the disturbance of the divergence runs.
- The histories of F-1072 are recorded for `[mesh.sliding]` only. A run with `dynamic_mesh.region_motion` has none.

## The case

A flat plate of chord `c = 1` m and thickness 0.06 m along x, hinged at mid-chord at the origin (axis z), in a stream `U = 1` m/s along x, `rho = 1`, `nu = 0.01`: **Re = 100** on the chord, laminar and steady at the angles used. A stream from
the hinge side turns a flap back; hinged at mid-chord the lift acts ahead of the hinge, so `dM/dtheta > 0` and there is a divergence stiffness.

Domain `-3.5 <= x <= 5.5`, `-3.03 <= y <= 3.03`, one layer of depth 0.1 m. Inlet with fixed velocity, outlet with fixed pressure, symmetry above and below. The narrow domain does not matter for the comparison, because every run has it.
Structured mesh with the plate cut out. Coarse: 39 x 26 cells less 13 x 2 = 988 cells, first cell 0.03 m; base: every interval halved, 3952 cells; fine: halved again, 15808 cells.

`piso`, implicit Euler, `linear_upwind`, two non-orthogonal correctors, relative tolerances 1e-10. `dt` 0.04, 0.02 and 0.01 s on the three meshes. `deformation = "smoothing"` with `inverse_volume`, the four outer patches fixed. Explicit coupling: the
flap's inertia is about ten times the added inertia `pi rho c^4/128` per depth.

- **Fixed-angle runs.** A prescribed `region_motion` takes the flap to `theta_i` as `theta_i (1 - exp(-2 t))` and holds it: `theta_i` = 0, 1.5, 3, 4.5 and 6 degrees, to `t = 30` s. `M(theta_i)` is the moment report of the plate about the hinge at the end.
- **The curve.** The flow is symmetric, so `M` is odd: the polynomial `a1 theta + a3 theta^3 + a5 theta^5 + a7 theta^7` through the four angles. `a1` is `dM/dtheta` at zero.
- **Stiffness** is registered as a multiple of that slope, `k = r a1`, since the slope is a result. Divergence is at `r = 1`.
- **Solved runs.** Inertia `0.5 a1` and a damper `0.7 a1` (in SI numbers, with `c/U = 1` s), which changes no equilibrium. Equilibrium: rest angle `theta0` = 2 degrees, `r` = 2 and 4, to `t = 30` s. Divergence: `theta0 = 0`, initial speed 0.003 rad/s, `r` = 0.7 and
  1.3; the run ends when the angle passes 3 degrees, else at `t = 40` s (0.7) or 25 s (1.3).

**"Classified as divergence by motion-history-and-outcomes"** (acceptance). The rules of ADR 1260 know no outcome of that name. A static divergence is their `runaway`: the speed still rises at the end, the net torque drives it, and no
balance is ahead. The test makes the `MotionHistory` of the run, row by row, from the state the run reports and the laws of its spring and damper, and gives it to `motion_outcomes::classify`. Divergence means that `runaway` fires and that the angle passes 3
degrees. That a run on a dynamic mesh writes its history itself is a follow-up. Taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation).

## Checks

`crates/rcfd-api/tests/sprung_flap_f1084.rs`. "Relative" for an angle is over the root. No row's value is known; every estimate is by reasoning.

| id / check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| M0 the moment at angle 0, over that at 6 degrees | `<= 1e-6` | symmetry of mesh and flow; tolerances row "closed form", exact for the discrete problem | 1e-9 | 1000 | code verification |
| M1 the fixed-angle runs are steady: change of `M` over the last 5 s | relative `<= 1e-4` | the reference must be a fifth of E1's limit or better | 1e-5 | 10 | solution verification |
| M2 the curve: the root for each `r` of E1 with the angle 4.5 degrees left out against that with all four | relative `<= 1e-3` | as M1 | 1e-4 | 10 | solution verification |
| E1 the equilibrium angle at `r` = 2 and 4 against the root of `k (theta - theta0) = M(theta)`, base mesh | relative `<= 5e-3`, each | acceptance ("within a registered limit"); half of the shift that EN asks for | 5e-4 | 10 | solution verification |
| E2 the solved flap is at rest: `abs(theta')` times 1 s over the angle, at the end | `<= 1e-4` | as M1 | 1e-6 | 100 | solution verification |
| EN control of E1: the solved angle against the root for a moment 5 % smaller, and against the rest angle | relative `>= 1e-2`, each | negative control of E1 | 5e-2 and 1.6e-2; 0.5 and 0.25 | 1.6 | solution verification |
| D1 `r = 0.7`: the angle passes 3 degrees, and `runaway` fires | both | acceptance | at about 18 s | none | solution verification |
| D2 `r = 1.3`: `runaway` does not fire; the angle at the end over its largest | does not; `<= 0.2` | acceptance ("above it does not"); control of D1 | 0.01 | 20 | solution verification |
| DH the history of D1 and D2: inertia times acceleration against the sum of its torques, over the largest torque | `<= 1e-12` | tolerances row "two routes", rounding; ADR 1260 T1 | 1e-15 | 1000 | code verification |
| T1 the time step: the equilibrium angle at `r = 2` with `dt` halved | relative `<= 5e-3` | acceptance ("less than a registered limit"); ADR 1258 H2 | 1e-3 | 5 | solution verification |
| G1 the mesh: `M` at 4.5 degrees, base against fine (step halved with the cells), at `t = 20` s | relative `<= 5e-2` | the reference is the solver's own curve, so its own error is stated; no row of the tolerance table fits a body with sharp corners | 2e-2 | 2.5 | solution verification |
| G2 the change from coarse to base is larger than that from base to fine; the ratio is recorded | larger | grid convergence | 2 to 3 | none | solution verification |
| Q the fast form for every run of the suite: E1, E2, EN (`r = 2`), D1, D2 and DH on the coarse mesh, its curve from 1.5, 3 and 4.5 degrees | the limits above | as above | as above | as above | solution verification |
| X existing tests, unedited: `region_motion_f1070`, `motion_outcomes_f1072`, `baseline_hashes`; rcfd-cli `docs_site` | 0 failed | rules 3 and 7 | 0 failed | exact | unchanged default output |

The rows on the base and fine meshes are ignored records, run once by name; Q runs with the suite in release.

**Mutations**, on a copy with a target folder of its own, against Q: MU1 the fluid torque on a solved rotation times 0.9 (E1; committed); MU2 the mesh turns by 0.9 of the solved angle (E1); MU3 the spring ignores its rest angle (E1); MU4 the runaway rule asks for a
resisting torque (D1).

**Run time**, estimated from ADR 1258 (0.14 s a step on about 12 000 cells): 17 000 steps on the base mesh at about 0.1 s and 2000 on the fine at about 0.6 s, 25 to 40 minutes with 2 test threads. Q about one minute.

## Decision rule

**Done** if every row meets its limit in the one registered run and every mutation is caught. A row that misses is recorded with its limit, becomes an ignored `*_known_miss` test, and the item is partial.

## Not covered

Agreement with a measurement; flutter and any motion with an unsteady wake; other Reynolds numbers, hinges and thicknesses; the strong coupling; a history file of a run on a dynamic mesh; angles above 6 degrees.

## Open question for the maintainer

May `runaway` of ADR 1260 stand for "divergence" of the acceptance, with the history made by the test? Recommended: yes, with the recorder on dynamic meshes as a follow-up. The alternative is a rule of its own on the angle, which needs a new
registration of F-1072's rules.
