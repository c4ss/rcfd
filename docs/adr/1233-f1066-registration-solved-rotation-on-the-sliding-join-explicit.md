# ADR 1233: F-1066 registration: a solved rotation drives the sliding rotor zone, explicit coupling

Status: **REGISTERED 2026-12-17, written before any code of F-1066 and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Fable 5.2 (`claude-fable-5-2`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1066-solved-rotation-sliding-explicit.md` and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 6. Branch `f1066-solved-rotation-sliding-explicit`, base 6f7602be6 (the
brief commit, on F-1065's head b6dd48f49), worktree
`E:/projects/cfd/rcfd/.claude/worktrees/f1066-solved-rotation-sliding-explicit`, scratch folder
`E:/projects/cfd/w49i-work/f1066-solved-rotation-sliding-explicit-scratch`. The part is the whole item.

Size (agent): done; 0; 0; 1; 600000

(Expected done; no further registration; no single test over two minutes on the shared machine; one question for the
maintainer, on the symmetry planes found below; about 600 000 bytes read.)

## What was read

AGENTS.md, the rules (version 6) and the brief, whole. The entries of F-1062 to F-1069 in `docs/roadmap.json`. ADR 0941
decisions D1 to D10 and its data model (D10 gives the closed forms used below). ADR 1232 whole, with its amendments and
addenda. The code: `crates/rcfd-fv/src/motion_mesh.rs` (whole), `crates/rcfd-fv/src/region_dof.rs` (lines 1 to 925 and the
public items after them), `crates/rcfd-fv/src/sixdof.rs` (`patch_force_moment` and `face_loads`, lines 575 to 741),
`crates/rcfd-fv/src/sliding.rs` and `sliding_periodic.rs` (the rotor wall conditions), `crates/rcfd-fv/src/bc.rs`
(`FaceCoeffs`, `Symmetry`), `crates/rcfd-api/src/sim/sliding.rs` (lines 560 to 846), the tests
`crates/rcfd-api/tests/motion_mesh_f1065.rs` (whole) and `sliding_case_f303.rs` (its case text), the schema entry of
`solver.component_diagonal` and `docs/process/tolerances.md`.

No published source is needed beyond ADR 0941 D10, which derives the closed forms from first principles (circular Couette
flow; its table-torque form agrees with Pedersen and Dahlberg 2024, Eq. 50 to 52, read for ADR 0941). The derivations
this registration adds are below. No vendor document was read.

## Arithmetic and probes done beforehand

Nothing of F-1066 existed when these were made; they use a script and the prescribed speed of F-1065.

**The 1D model** (`model1d.py`, `model_cases.py` in the scratch folder). The rotor in the annulus is the linear problem
`u_t = nu (u'' + u'/r - u/r^2)`, `u(R1) = Omega R1`, `u(R2) = 0`, `I Omega' = Q(Omega) + T`,
`T = 2 pi R1^2 L mu (u' - u/r)` at `R1`. With `R1 = 1`, `R2 = 2`, `L = 0.1`, `rho = 1`:

- `c = 4 pi mu L R1^2 R2^2/(R2^2 - R1^2) = 1.6755160819145563 mu`.
- The fluid's inertia for a slowly changing speed. Write `u = Omega u0 + Omega' u1` with `u0` the Couette profile and
  `nu (u1'' + u1'/r - u1/r^2) = u0`, `u1 = 0` at both walls. The torque is then `T = -c Omega - I_a Omega'` with
  `I_a = -2 pi R1^2 L mu u1'(R1) = 0.19829 rho` (kg m^2, solved on 2000 radial intervals; independent of `nu`). The rigid
  inertia of the fluid is `I_f = rho pi L (R2^4 - R1^4)/2 = 2.356194490192345`.
- Quasi-steady decay: `(I + I_a) Omega' = -c Omega`, so the rate is `c/(I + I_a)` and the error of `exp(-c t/I)` is
  `(I_a/I) c t/I` to first order.
- Explicit coupling holds the torque of the start of the step: `I (Omega_{n+1} - Omega_n)/dt = -c Omega_n - I_a
  (Omega_n - Omega_{n-1})/dt`. Its characteristic equation `I z^2 + (c dt + I_a - I) z - I_a = 0` has both roots inside
  the unit circle when `I > I_a + c dt/2` (the root at `z = -1` leaves first; the product of the roots is `-I_a/I`). This
  is ADR 0941 D10's bound `dt < 2 I/c` with the fluid's inertia in it: `dt < 2 (I - I_a)/c`. It is a sufficient bound of
  the first-order model. The 1D model stepped as the code will step (implicit Euler fluid, the torque of the start of
  the step) stays bounded below it as well, at `I = 0.1` with `dt = 0.005`, because one step moves less fluid than `I_a`.
  The lag also shortens the decay by `c dt/(2 I)` relative.
- The registered cases in the 1D model, stepped as the code will step (no mesh error in it): S1 `4.82e-3` (first-order
  estimate `(I_a/I - c dt/(2I)) c T/I = 4.88e-3`), S2 `-3.5e-4` (the transient left at `8.04` time constants), S3
  `-2.9e-4` (`8.39` time constants), H `1.778e-7` (`c T/I = 1.778e-7`).

**The mesh error of the torque.** `patch_force_moment` takes the wall shear as `(u_b - u_c)/dn` (the slope at `R1 + h/4`
in place of `R1`, `h` the radial cell size) and the transposed term `-u/r` from the cell gradient (at `R1 + h/2`). For
the Couette profile both lower the torque, by `h/(4 R1)` and `h/(2 R1)`: `c_h/c - 1 = -3h/(4 R1)` to first order. With
16 radial cells in the rotor block, `h = 1/32` and the estimate is `-2.34e-2`.

**Probes with a prescribed speed** (`probe_solved_rotation_f1066.rs` and `probe_final.log` in the scratch folder: the
case text below with `[mesh.sliding] angular_velocity = 1`, stepped by `step_explicit` with `Prescribed::constant_speed`
from the Couette field, the torque read from `SlidingJoin::load`). They were needed because the first one failed:

1. With `nu = 10`, `dt = 0.01` and the default `solver.component_diagonal = "averaged"` the torque was `2.2 c` and the
   run diverged within 40 steps.
2. With `averaged` the symmetry planes at `zmin` and `zmax` act as a sink of the in-plane momentum. At `nu = 1`,
   `dt = 0.01`, `lz = 0.1` the steady torque was `2.69 c` and the velocity at `r = 1.48` was `0.135` against Couette's
   `0.404`. The excess over `c` was `4.94`, `1.69`, `0.51`, `0.13` for `lz = 0.05`, `0.1`, `0.2`, `0.4`, and the same at
   `Omega = 0.001` (so it is not the mesh motion). With `zero_gradient` planes, or with
   `solver.component_diagonal = "corrected"`, the torque was `c (1 - 1.6e-2)`. The cause is the mean of the component
   diagonals in the H operator (ADR 0010; the schema text of the key names symmetry planes): the z component has the
   plane's diagonal and the others do not. The checks below therefore set `component_diagonal = "corrected"`. This
   touches no default.
3. With `corrected` and six non-orthogonal correctors the run is unstable at a large cell diffusion number
   (`nu dt/h^2`): stable for 1500 steps at `nu dt = 0.01` (10.2 on the radial size), divergent at `0.02` and `0.04` and
   at `nu = 10`, `dt = 0.01`. This is the instability ADR 0214 describes; its consistent correctors do not combine with
   non-orthogonal correctors or with `corrected`. The checks take `nu dt = 0.005` (5.1), half the stable value.
4. The final set-up (`nu = 1`, `dt = 0.005`, `corrected`, 1200 steps): annulus `c_h/c - 1 = -1.5658e-2`, constant over
   the run; sector `-1.56e-2` to `-1.62e-2`, changing with the rotor position; net interface flux `1.7e-14` and
   `4.4e-14`; GCL `2.0e-14`; `0.061` and `0.011` s per step.

The measured `-1.57e-2` agrees in sign and order with the derived `-2.34e-2`. The limits below use the derived value as
the bound and the measured one as the estimate.

## Design

**`SolvedRotation`** in `crates/rcfd-fv/src/motion_mesh.rs`, beside `Prescribed` and `BodyMotion`: a `MotionSource` over
F-1062's `DofSystem` (with the connectors of F-1063 and F-1064 when built by `with_connectors`).

```rust
pub struct SolvedRotation { /* the accepted system, the trial system, the DOF, its axis and origin, ... */ }
impl SolvedRotation {
    pub fn new(system: DofSystem, motion: &str, dof: &str, integrator: Integrator, sectors: usize)
        -> Result<SolvedRotation, String>;
    pub fn system(&self) -> &DofSystem;   // the accepted state
    pub fn fluid_torque(&self) -> f64;    // the fluid torque about the axis of the last trial [N m]
}
```

- `new` refuses, naming the motion and the DOF, a motion or DOF the system does not have and a DOF that is not a
  rotation, and refuses `sectors = 0`. The axis and origin are the DOF's own; `region_dof` gains the accessor
  `DofSystem::rotation_axis(i) -> Option<(Vec3, Vec3)>` (the unit axis and the origin; `None` for a translation).
- `moment_point` is the DOF's origin; `needs_load` is true.
- `trial(t, dt, load)` clones the accepted system, gives the rotation DOF the generalised load
  `sectors * (axis . load.moment)` (the form of `DofSystem::generalized_loads` for a moment about the origin) and every
  other DOF none, and advances it by `dt` with the integrator. The pose is the turn `angle = q - q(0)`, `speed = q'`,
  `acceleration = q''` and `RigidMap::AxisAngle` about the DOF's axis. An error of the system (a table left with
  `refuse`, a run ended by a limit) is returned, so `step_explicit` stops before the flow step. `accept` keeps the trial.
- `sectors`: the join of a sector pair carries one of `N` equal sectors of the rotor, so the torque on the whole rotor
  is `N` times the torque on the sector's walls. The annulus takes 1.

**`SlidingJoin::set_wall_speed(&self, s, omega)`**: the rotor faces of the join's wall patches get the velocity
`omega a x (x_f - o)` on the current mesh (nothing for walls at rest). A motion that starts at a speed other than zero
calls it once before the first step: the load of the start of the first step is read from the wall values, which the
case gives as zero.

**The step** is `step_explicit` of ADR 1232, unchanged: `SlidingJoin::load` about the source's origin (the fluid load of
the start of the step), `trial`, the joined mesh at the pose's angle with the rotor walls at the pose's speed (the speed
of the end of the step), the flow step, both `accept`. Nothing is forked.

No case key is added: `[motions]`, `[connectors]` and `[mesh.sliding] motion =` are F-1069's. The case tree and
`sim/sliding.rs` are not changed. Public signatures added: `SolvedRotation` and its three functions,
`SlidingJoin::set_wall_speed`, `DofSystem::rotation_axis`. None changes. Shared files changed:
`crates/rcfd-fv/src/motion_mesh.rs`, `crates/rcfd-fv/src/region_dof.rs` (the accessor only). No schema entry, golden or
hash table changes.

## The cases

The pairs of `motion_mesh_f1065.rs` with 16 radial cells in the rotor block: annulus `144 x 16 x 1` against
`120 x 8 x 1`, sector of 60 degrees `24 x 16 x 1` against `20 x 8 x 1`, `r_in = 1`, `r_interface = 1.5`, `r_out = 2`,
`lz = 0.1`; walls `inner` (the rotor's, rotating) and `outer` (at rest), symmetry at `zmin` and `zmax`; `rho = 1`,
`nu = 1`, so `c = 1.6755160819145563`; piso, central convection, six non-orthogonal correctors, the tolerances of ADR
0646's case text, `component_diagonal = "corrected"`, `dt = 0.005`. The tree builds the solver and never steps; the test
steps the library's `SlidingJoin` and source, as `motion_mesh_f1065.rs` does. The DOF system is integrated with RK4.
The sector's source takes `sectors = 6`, and every inertia and torque below is that of the whole rotor on both pairs.

- **T0**: prescribed `Omega = 1` from the Couette field, 200 steps; `c_h` is the mean of `-sectors T_z/Omega` over the
  last 100 steps.
- **S1**: a free rotor, `I = 20` (`I/I_a = 100.9`, `I/I_f = 8.5`), `Omega0 = 1`, the Couette field of `Omega0`, the
  walls set to `Omega0`; 1200 steps (`T = 6`, `c T/I = 0.5027`).
- **S2**: a constant torque `Q0 = c` (a `ConstantLoad` connector), `I = 1`, from rest; 1150 steps (`8.04` time constants
  `(I + I_a)/c`). The balance speed is `Q0/c = 1`.
- **S3**: a table torque `a - b Omega` with `a = 2c`, `b = c` (a table against speed with the points `[0, 2c]` and
  `[4, -2c]`, `refuse`), `I = 1`, from rest; 600 steps (`8.39` time constants `(I + I_a)/(b + c)`). The balance speed is
  `a/(b + c) = 1`.
- **H**: `I = 1e6 I_f = 2.356194490192345e6`, `Omega0 = 1`, the Couette field, the walls set; 50 steps (`T = 0.25`),
  and the same 50 steps with `Prescribed::constant_speed(1)` from the same state.

Inertia ratios and the explicit bound: `I_a + c dt/2 = 0.2025`. S2 and S3 have `I = 1` (4.9 times the bound,
`I/I_a = 5.0`), S1 has `I = 20`.

## Checks

Kinds by rule 14. `e_q = 4.82e-3` is S1's quasi-steady and lag error in the 1D model; `e_m = 3h/(4 R1) = 2.34375e-2`
is the derived mesh error of the torque; `1e-3` is row 3 of the tolerance table (a closed form exact for the continuum
only) and covers the transient left at the end of S2 and S3. Every row is measured on the annulus and on the sector
pair and must hold on both. "Acceptance" as a source means F-1066's acceptance, which leaves the limit to this
registration; the derivation is in the section above.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| T0 the torque of the prescribed Couette run: `abs(c_h/c - 1)` | `<= 2.35e-2` | acceptance (mesh error); `e_m` | `1.57e-2`, `1.62e-2` | 1.45 | code verification |
| S1 a free rotor decays as `exp(-c t/I)`: the largest `abs(Omega_n/(Omega0 exp(-c t_n/I)) - 1)` over the steps | `<= 2.15e-2` | acceptance; `2 e_q + e_m c T/I` | `1.27e-2` | 1.7 | code verification |
| S1h the same against `exp(-c_h t/I)` with T0's `c_h` | `<= 9.7e-3` | acceptance (quasi-steady error); `2 e_q` | `4.82e-3` | 2.0 | code verification |
| S2 a constant torque reaches `Q0/c`: `abs(Omega_end c/Q0 - 1)` | `<= 2.45e-2` | acceptance; `e_m + 1e-3` | `1.56e-2` | 1.6 | code verification |
| S2h `abs(Omega_end c_h/Q0 - 1)` | `<= 1e-3` | tolerances row 3 | `3.5e-4` | 2.9 | code verification |
| S3 a table torque reaches `a/(b + c)`: `abs(Omega_end (b + c)/a - 1)` | `<= 1.28e-2` | acceptance; `e_m c/(b + c) + 1e-3` | `7.6e-3` | 1.7 | code verification |
| S3h `abs(Omega_end (b + c_h)/a - 1)` | `<= 1e-3` | tolerances row 3 | `2.9e-4` | 3.4 | code verification |
| H1 the heavy rotor keeps its speed: the largest `abs(Omega_n/Omega0 - 1)` over the 50 steps | `<= 3.56e-7` | acceptance; `2 c T/I` | `1.75e-7` | 2.0 | code verification |
| H2 its run equals the prescribed run: the largest difference of the cell velocity over `Omega0 R1`, and of the mesh points [m], after 50 steps | `<= 8.9e-7` | acceptance; `5 c T/I` (the speed and the angle each differ by at most `c T/I`) | `2.0e-7`, `4.4e-8` | 4.5 | code verification |
| X1 explicit: in S2 at every step `Omega_{n+1}` against `Omega_n + dt (Q0 + sectors T_n)/I`, `T_n` the torque of `SlidingJoin::load` read by the test before the step, over the balance speed | `<= 1e-12` | acceptance ("the fluid load of the start of the step"); tolerances row 2 | `1e-15` | 1000 | code verification |
| X2 the rotor walls take the current speed: in S2 after every step the largest `abs(u_b - Omega_{n+1} a x x_f)` over the faces of `inner` | `<= 1e-12` m/s | acceptance ("the rotor walls taking the current speed"); tolerances row 2 | `1e-15` | 1000 | code verification |
| G interface mass and GCL at every step of S1, S2, S3 and H: the net interface flux over (1 m/s times the interface area), and the GCL residual of the step data | `<= 1e-10`, `<= 1e-12` | F-250 acceptance (1e-10 relative per step); ADR 0637 and ADR 0646 rows M1 | `5e-14`, `2e-14` | 2000, 50 | code verification |
| P the sector run of S2 passes at least one pitch (its image at the end) | `>= 1` | ADR 0646 P1 | 4 | | code verification |
| R1 `SolvedRotation::new` refuses an unknown motion, an unknown DOF, a translation DOF and `sectors = 0` | refused, the message naming the motion and the DOF (or the sectors) | acceptance ("a solved rotation"); rule 1 | refused | exact | code verification |
| R2 a table torque with `refuse` whose speed leaves its range stops the step | `step_explicit` returns the error naming the connector, the solver's time unchanged | F-1063 acceptance ("stops the step with refuse naming the connector") | refused | exact | code verification |
| S1c the sector pair with `sectors = 1` | S1's measure `> 2.15e-2` negative control of S1 | `0.52` | | code verification (negative control of S1) |
| S2c, S3c the runs of S2 and S3 at two time constants (steps 286 and 143) | the measures of S2 and S3 `> 2.45e-2`, `> 1.28e-2` negative control of S2, S3 | `0.12`, `0.13` | | code verification (negative control of S2, S3) |
| Hc the first 50 steps of S1 (`I = 20`) | H1's measure `> 3.56e-7` negative control of H1 | `2.1e-2` | | code verification (negative control of H1) |
| B the hashes of `motion_mesh_bits_f1065` (B1, B2, D1 to D6 of ADR 1232), unedited | equal | acceptance ("cases without a solved motion keep their bits"); tolerances row 1 | equal | exact | unchanged default output |
| BH `cargo test -p rcfd-api --release --test baseline_hashes` | unchanged, passing | rule 3 | passing | exact | unchanged default output |
| E the existing files, unedited: `motion_mesh_f1065`, the list of ADR 1232 row E, `region_dof_f1062`, `region_dof_f1063`, `region_dof_f1064` of rcfd-fv, and the `--lib` tests of `rcfd-fv` and `rcfd-api` | pass (heavy ignored records not run) | rule 3, rule 7 | pass | exact | unchanged default output |

The sector pair passes the same checks (the acceptance's choice "passes or is refused"): nothing in the sector is
refused, and no limit of its own is registered.

### Mutations (rule 16)

Each against the new test file; MU1 is committed as `crates/rcfd-api/tests/solved_rotation_f1066.mutation.patch`.

- MU1 `SolvedRotation::trial` gives the fluid torque the other sign: S1, S2, S3, X1 expected.
- MU2 the factor `sectors` is dropped: the sector's S1, S2, S3 and X1 expected, the annulus not.
- MU3 the pose's speed is 0 (the walls do not take the speed): X2, S1, S2, S3, H2 expected.
- MU4 the pose's angle is that of the accepted state (one step late): H2 expected.
- MU5 `accept` does not keep the trial: S1, S2, S3, X1 expected.
- MU6 `set_wall_speed` does nothing: S1 and H expected.

## Decision rule

Done when every row above is met on both pairs. Partial when a row that carries an acceptance clause (S1, S2, S3, H1, H2,
X1, X2, G, B, BH, E) misses or is not run on either pair: the miss is kept as a `*_known_miss` test with its limit and
diagnosed. A miss of T0, S1h, S2h, S3h, P, R1 or R2 alone is reported and diagnosed and makes the item partial as well,
because they carry the proof that the acceptance rows are met for the right reason. A failed negative control makes its
check's row unproven and the item partial. Todo if a solved source cannot drive the join at all.

## What is not covered

Case keys and the tree (F-1069). The sub-iterated coupling, a rotor below the explicit bound and the torsionally sprung
rotor (F-1067). The history file (F-1072). A translation DOF, and a motion with more than one DOF that the fluid loads:
only the rotation takes the fluid torque. A wall patch that holds rotor and stator faces: `SlidingJoin::load` sums the
whole patch, as ADR 1232 left it. The source's axis is not compared with the pair's axis (F-1069's diagnostics). Turbulent
flow (the join is laminar, F-303). The symmetry planes with `component_diagonal = "averaged"` (probe 2) and the
instability at a large cell diffusion number (probe 3) are properties of the solver that this item works around in its
cases and does not change.

## Amendment 1 (2026-12-17): the three control rows, one cell short

Written after `python scripts/process_report.py --check` on the registration commit and before any code or run of a
check. An edit of mine before the commit dropped the bar between the limit and the source in the three control rows, so
each row is one cell short and its kind reads as empty. No limit, estimate or check changes. The rows are:

| Check | Limit | Source | Estimate | Kind |
| --- | --- | --- | --- | --- |
| S1c the sector pair with `sectors = 1` | S1's measure `> 2.15e-2` | negative control of S1 | `0.52` | code verification |
| S2c, S3c the runs of S2 and S3 at two time constants (steps 286 and 143) | the measures of S2 and S3 `> 2.45e-2`, `> 1.28e-2` | negative control of S2, S3 | `0.12`, `0.13` | code verification |
| Hc the first 50 steps of S1 (`I = 20`) | H1's measure `> 3.56e-7` | negative control of H1 | `2.1e-2` | code verification |

Their kinds for the process report (the table form of ADR 1232 amendment 1):

| Id | Kind |
| --- | --- |
| S1c the sector pair with `sectors = 1` | code verification (negative control of S1) |
| S2c, S3c the runs of S2 and S3 at two time constants (steps 286 and 143) | code verification (negative control of S2, S3) |
| Hc the first 50 steps of S1 (`I = 20`) | code verification (negative control of H1) |

The report also names two things left to the lead (rule 9): the brief has no reading list, and ADR 1232 cites no brief
file; and two generated files that are only not current (`docs/adr/index.md`, `docs/reference-data.md`).
