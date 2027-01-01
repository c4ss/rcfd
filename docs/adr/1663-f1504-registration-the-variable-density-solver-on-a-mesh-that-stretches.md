# ADR 1663: F-1504 registration: the variable-density solver on a mesh that stretches

Status: **REGISTERED 2026-12-27, before any code of F-1504 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/vd-moving-mesh.md` ([the brief](briefs/vd-moving-mesh.md)). Rules: `docs/process/agent-rules.md`, version 10. The solver is that of [ADR 0005](0005-variable-density-pressure-based.md) and [ADR 0009](0009-transient-variable-density.md); the moving mesh is that of [ADR 0033](0033-wave20b-dynamic-mesh.md). Everything below is derived here from the conservation laws; no other source was used.

Size (agent): partial; 0; 1; 0; 420000

## In short

- The transient solver of `fluid.density = "ideal_gas"` or `"real_gas"` takes a step on a mesh whose points moved, with the same number of cells and faces. The mesh may come from any file.
- Laminar, implicit Euler, `deformation = "smoothing"` with a prescribed motion. Everything else stays refused, with a message.
- The acceptance of F-1504 also asks for k-omega SST. That needs F-1503 and is not part of this work, so this ADR can end at "partial" at best.

## Equations

`u` is the gas velocity, `w` the velocity of the mesh. For a cell whose volume goes from `V0` to `V1` during the step `dt`:

    d/dt int rho dV      + oint rho (u - w).n dA      = 0
    d/dt int rho u dV    + oint rho u (u - w).n dA    = - oint p n dA + viscous
    d/dt int rho h0 dV   + oint rho h0 (u - w).n dA   = d/dt int p dV - oint p w.n dA + div(k grad T)

`h0 = h + |u|^2/2`. The last line is the energy equation of ADR 0009 with the pressure term `int dp/dt dV` written for a moving cell.

**Mesh flux.** `m_f = W_f/dt`, with `W_f` the exact volume that face `f` sweeps in the step (ADR 0033 D2). The sum of `m_f` over the faces of a cell is `(V1 - V0)/dt` to rounding: that is the geometric conservation law, and it is why a uniform state stays uniform.

**Mass.** The solver's mass flux `phi_f` becomes the flux through the moving face, `rho_f (u_f.S_f - m_f)`, with the new area vector `S_f`. Then

    (rho1 V1 - rho0 V0)/dt + sum_f phi_f = 0

Density upwinding and the compressibility term take the direction of this flux.

**Momentum and energy** use the same `phi_f`, so both are carried by the flux that conserves mass. The old level enters with the old volume.

**Pressure term of the energy equation (compressible mode):**

    V0 (p1 - p0)/dt - sum_f (p_f - p_c) m_f        p_c the cell's new pressure, p_f that of the face

This is `d(pV)/dt - sum p_f m_f` rewritten with the geometric law. It is exactly `V0 dp/dt` for uniform pressure. Summed over all cells the inner faces cancel, and the total energy `sum (rho h0 - p) V` changes by exactly `- dt sum_walls p_b m_b`: the work of the walls.

**Low-Mach mode:** `V0 (P1 - P0)/dt`. For a closed adiabatic volume the sum over the cells gives `(P1 V1 - P0 V0)/(gamma - 1) = - P1 (V1 - V0)`, the first law for one step.

**Pressure level of a closed volume.** The mass in the volume is known: the old mass, less what went through the boundary (nothing). In compressible mode the level is shifted after every inner iteration until `sum rho(p, T) V1` is that mass; for an ideal gas one shift is exact. In low-Mach mode `P = M R / sum(V1/T)`. Both are the rules of ADR 0009 with the new volumes. A wall lets nothing through: its flux is set to zero, not computed as a difference.

**Moving walls.** The wall velocity carries exactly the swept volume, `u_b.S = m_f` (ADR 0033 D3). The pressure gradient on such a wall is `dp/dn = - rho n.a`, `a` the acceleration of the wall.

**Interpolated flux (Rhie-Chow).** The old-level part is `phi - rho_f (u_f.S - m_f)` of the old step on the old mesh, scaled per face by the interpolated `V0/V1`, as the incompressible step does.

**Unmoved mesh.** All volume ratios are 1 and all mesh fluxes 0, so each formula falls back to that of today. A run without a dynamic mesh does not enter the new code.

## Refused, with a message

| What | Why |
|---|---|
| turbulence | F-1503 first |
| species, particles, momentum sources, statistics, rheology, restart | refused for every pressure-based moving mesh today, or for this solver |
| `solver.time_scheme` other than `euler` | three levels need the three-level flux of ADR 0379; not in this item |
| `deformation` `rigid`, `layering`, `remeshing` | rigid needs no stretching and has walls at rest to carry; the others change the cells |
| `motion = "six_dof"`, a solved region motion, written force reports | the load on the body is that of the constant-density solver |
| gravity | the balanced body force has no moving form yet |
| a wall or inlet that the mesh pushes through | a fixed face whose swept flux is above 1e-6 of its area times the largest mesh speed: the message names the patch |

## Checks

Limits come from the acceptance of F-1504 ("acc.") or a row of `docs/process/tolerances.md` ("tol.").

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| U1 | Uniform flow through a box, inner points moved at random phases for 10 steps, compressible and low-Mach: largest change of `p`, `T` (relative) and `u` (relative to its size) | 1e-12 | acc. | 1e-14: rounding of the areas, 1e-16, times 10 steps, and the solvers' absolute stop | 100 | code verification |
| U2 | The same on tetrahedra | 1e-12 | acc. | 1e-14 | 100 | code verification |
| C1 | Closed cylinder of tetrahedra from a mesh file, one end pushed in by 0.4 of the length and drawn out again in 100 steps, slip side, adiabatic, Mach below 0.01: `p V^gamma` at every step against the start | 2 percent | acc. (F-230) | 0.4 percent: implicit Euler loses `gamma (gamma-1)/2 (dV/V)^2` per step | 5 | code verification |
| C2 | The same run: change of the mass in each step, relative | 1e-12 | acc. | 1e-15 to 1e-14: a sum of about 1000 rounded products | 100 | code verification |
| C3 | The same run: compression alone (first half) reaches the pressure ratio `(V0/V)^gamma`, 2.04 | 2 percent | acc. | 0.2 percent | 10 | code verification |
| E1 | A closed box with uneven temperature, a pressure that starts 5 percent uneven and moving inner points, one wall pushed in: change of the total energy against the wall's work, summed over 20 steps, relative to the work | 1e-6 | tol. closed form, exact for the discrete problem | 1e-8: inner tolerance 1e-11 over a work of 1e-2 of the energy per step, 2.5 for the enthalpy | 100 | code verification |
| O1 | Order in time, box pushed in at constant speed, exact solution below: from successive differences at `dt`, `dt/2`, `dt/4` on one mesh | 0.9 to 1.5 | tol. order (formal 1 less 0.1; within 0.5) | 1.0 | 0.1 | solution verification |
| O2 | Order in space, the same solution, `dt` in proportion to `h^2`: error of `T` in the L2 norm on 16, 32, 64 cells | 1.5 to 2.5 | tol. order (within 0.5) | 1.8 to 2.0 | 0.3 | solution verification |
| B1 | A run whose mesh does not move, by the moving step, against the fixed step: every bit of `p`, `T`, `u`, `rho`, `phi` (the two zeros count as equal), both modes | 0 differences | tol. bit identity | 0 | none | unchanged default output |
| B2 | `baseline_hashes` | unchanged | acc., tol. bit identity | 0 | none | unchanged default output |
| R1 | Each refusal of the table that a case file can state gives its message | all | task of the brief | all | none | code verification |
| R2 | The mesh pushed through a wall: message with the name of the patch | given | task of the brief | given | none | code verification |
| N1 | Planted fault: the pressure term of the energy equation takes the new volume `V1` instead of `V0`. E1 must fail | E1 above 1e-6 | negative control of E1 | 1e-2 of the work: `(p1 - p0)(V1 - V0)` against `p (V1 - V0)` | 10000 | code verification |
| N2 | Planted fault: the mesh flux left out of the mass flux. U1 must fail | U1 above 1e-12 | negative control of U1 | 1e-3 or more | 1e9 | code verification |

**Exact solution of O1 and O2.** A box of length `L(t) = L0 + L' t` with one end moving at constant speed, walls slip and adiabatic, `k = 0`. With `X = x L0/L`:

    u = x L'/L,   p = p0 (L0/L)^gamma,   T = T0(X) (L0/L)^(gamma-1),   T0(X) = T00 (1 + 0.1 cos(pi X/L0))

Each particle moves at constant speed, so nothing accelerates and uniform pressure satisfies the momentum equation; the viscous force of a linear velocity is zero. Mass and energy follow by inserting. No source term is needed. The inner mesh points move with the box and wobble besides, so that gas crosses the faces.

**Decision rule.** All of U1, U2, C1, C2, C3, E1, O1, O2, B1, B2, R1, R2, N1 and N2 met: the laminar part of F-1504 is done and the item is "partial", with k-omega SST open. One missed: it is reported as measured, its limit stays, and the item is "partial" with that gap named, except B2, whose miss forbids a merge.

**Heavy runs:** one hosted run at most beyond the checks of the pull request.

## Not covered

- Turbulence (F-1503), species, two steps back in time (`bdf2`), gravity, bodies that move by their load, layers, remeshing.
- Validation against a measured case. All checks are against closed forms and conservation.
- Fast motion. Where the wall moves at a good part of the speed of sound the solver is that of ADR 0009, which claims no shocks.
- Viscous work is left out of the energy balance unless `energy.viscous_heating` is set, as before.

## Amendment 1 (2026-12-27, before any run of its check)

F-1554 ([ADR 1662](1662-f1554-registration-several-walls-each-with-its-own-motion.md)) gives several walls a motion of their own. This solver takes them too: the moving step places every wall by its own law, watches the worst cell and records the monitors `worst_cell_ratio` and `worst_cell` as the other solvers do. One check is added; the others stay.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| C4 | A closed box, both ends pushed in by laws of their own (0.2 of the length evenly, 0.15 by a cosine) in 50 steps, both modes: `p V^gamma` at every step | 2 percent | acc. (F-230) | 0.3 percent, the formula of C1 | 6 | code verification |
| C4 | The same run: mass in each step | 1e-12 | acc. | 1e-14 | 100 | code verification |
| C4 | The same run: place of both ends against their laws, over the length | 1e-9 | tol. closed form, exact for the discrete problem | 1e-15 | 1e6 | code verification |

## Addendum 1, 2026-12-28: the closed cylinder breaks off on Linux

C1, C2 and C3 are met on Windows and **missed on Linux**, in both modes. On Linux the solver stops with "diverged (non-finite inner iteration)" in the first half of the run, while the gas is pushed together. The limits stay and no test is skipped.

| | Linux | Windows |
|---|---|---|
| Cells that the mesh generator makes of the same cylinder | 575 | 589 |
| `compressible` | diverges at 0.040 s of 0.1 s | C1 3.6e-3 (limit 2e-2), C2 2.1e-15 (1e-12), C3 2.0482 for 2.0445 (2e-2) |
| `low_mach` | diverges at 0.041 s of 0.1 s | C1 3.6e-3, C2 3.1e-15, C3 2.0482 for 2.0445 |

Runs: 52262718830, Linux at 4b0ade3cd and Windows at 560d9aacf; 52261192922, Linux at 560d9aacf with the same two times. So the repair of ADR 1671, amendment 1, which lies between the two commits, is not the cause. The checks of the pull request run on Windows and do not show the failure.

**The cause**, found after these runs, stands in amendment 2: the default convection scheme on very flat tetrahedra. It is the mesh and not the system that decides. The closed box of C4 is met on Linux in both modes (1.1e-3), and so are the tests of `varden_moving_f1504.rs`.

## Amendment 2 (2026-12-28, before its run)

C1 to C3 met on Windows and missed on Linux: the run ends at 0.040 s (compressible) and 0.041 s (low Mach) of 0.1 s. The mesher gives another mesh there, 575 cells instead of 589. The cause is that of V8 in amendment 9 of [ADR 1673](1673-f1509-registration-a-run-changes-to-another-mesh-on-the-way.md): the default scheme `linear_upwind` has no limiter, and on very flat tetrahedra its lagged part makes the inner iterations grow. It needs no moving mesh.

The case of C1 to C3 takes `solver.convection = "upwind"`. Limits, steps and motion stay. It must be met on Linux and on Windows. That this cures the Linux mesh of this case as well is what the run shows; before it, it is inferred from V8 and from three meshes at rest.

**Runs 52268799506 and 52271764957.** Met on both systems and in both modes.

| Check | Limit | Linux, 575 cells | Windows, 589 cells |
|---|---|---|---|
| C1 | 2 percent | 0.363 percent | 0.363 percent |
| C2 | 1e-12 | 2.4e-15 at most | 2.6e-15 at most |
| C3 | 2 percent of 2.0445 | 2.0482 | 2.0482 |

The weakness of the default scheme itself is not cured by this. It is F-1649.
