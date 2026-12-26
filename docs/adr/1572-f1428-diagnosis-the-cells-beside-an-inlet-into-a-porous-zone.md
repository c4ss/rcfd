# ADR 1572: F-1428 diagnosis: the cells beside an inlet into a porous zone

Status: **REGISTERED 2026-12-26, written before any run of its checks.** No solver code is changed by this record. Results go in addenda at the end; nothing above them is changed after a run.

Brief: `docs/adr/briefs/f1428-porous-inlet.md`. Rules: `docs/process/agent-rules.md`, version 8. Found in [ADR 1565](1565-f1428-registration-a-residual-norm-that-knows-what-rounding-can-resolve.md), amendment 2: in the converged packed bed the cells beside the inlet have 0.086 m/s instead of 0.15 m/s.

Size (agent): done; 1; 0; 1; 111000

## By hand

The bed lies between symmetry planes, fills the whole channel, and the inlet velocity is uniform. Continuity gives `u = U` everywhere. With a resistance `K` (1/s) the momentum equation gives `dp/dx = -K U` everywhere, **up to the inlet face**. There is no wall layer, no entry length and nothing for the mesh to resolve. So 0.086 m/s cannot be right for any mesh.

What the solver does, read in `simple.rs` and `pressure.rs`: where the velocity is prescribed, `pressure_bc` sets the pressure gradient at the face to **zero**; only a body force changes that, and a porous zone is not one, it is an implicit sink. The first cell takes its gradient from its two faces. The inner one has the right slope, the outer one says "flat", so the cell sees half of `K U`:

`U (u_1 - U) / h + K u_1 = K U / 2`, hence **`1 - u_1/U = (P/2) / (1 + P)` with `P = K h / U`** (upwind; inner slope taken as exact).

- Strong resistance, `P >> 1`: the first cell has **half** the velocity.
- It vanishes only for `P << 1`. In the packed bed `K` is about 1000 1/s, so `h` would have to be far below 0.15 mm in a bed of 1 m.
- The packed bed has `h = 0.025`, `P` about 150: the formula gives 0.5; measured 0.43. The resistance there grows with the cell's own velocity, which the formula leaves out.
- The fluxes through the faces keep `U`: mass is conserved. Wrong are the cell velocity, a resistance that depends on it, and the pressure: the inlet face has the pressure of the first cell centre, so `K U h / 2` is missing from the pressure drop, `1/(2 n)` of it with `n` cells.

It is the same gap that ADR 1539 closed for body forces, left open for a sink.

## Checks

Channel 1 m long, one zone, `darcy_forchheimer` without inertia (`K = nu / permeability`), `U = 1`, 40 cells long, 4 across, symmetry planes, `simplec`, upwind, targets 1e-10.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| P1 | control: `K = 0`: largest error of a cell velocity over `U` | `<= 1e-6` | tolerances.md, closed form exact for the discrete problem | 1e-12 | 1e6 | code verification |
| P2 | the fault: `K = 1000`, `P = 25`: error of the first cell | `>= 0.1` | a negative control of P1's row | 0.48 | 4.8 | code verification |
| P3 | the formula: `P` = 25, 2.5, 0.25, 0.025: measured over predicted error | `0.8 to 1.25` | design: the slope of the inner face is taken as exact | 1 | 1.25 | code verification |
| P4 | the control that removes only the cause: on the runner, the pressure gradient at faces of prescribed velocity becomes `-K u_n`, with the flux through them held; `K = 1000`: largest error of a cell velocity | `<= 1e-6` | as P1 | 1e-10 | 1e4 | code verification |
| P5 | the packed bed with P4's change: largest error against 0.15 m/s, and the pressure drop against Ergun over the 1 m | `<= 1e-6` each | as P1 | 1e-8 | 100 | code verification |

Information without limits: the same with `simple`, with `piso`, at a porous zone that begins inside the channel, and the pressure drop with and without the change.

Runs: hosted only, one job at a time, at most 2 job hours. The change of P4 is an environment variable on a gate branch and never on this one.

## Decision rule

**A fault** if P1 and P2 are met; its cause is the pressure condition if P4 is met too. Otherwise the cause is open. A repair is proposed, not made.

## Amendment 1, 2026-12-26, after run 51877442569 and before the next

P4 is missed as registered: with `simplec` the cells beside the **inlet** are exact, and what is left, 1.5e-2, sits in the last cells before the **outlet**. With `simple` the whole channel is exact to 2.4e-12. So the rest is not from the pressure condition at the inlet. Presumed cause: the known gap of SIMPLEC at a fixed-pressure face (ADR 0102), which an existing key closes. The limits stay; one check is added.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| P6 | as P4, and as P5 for the packed bed, with `simplec_boundary_compensation = true` too: largest error of a cell velocity | `<= 1e-6` | as P1 | 1e-9 | 1e3 | code verification |

## Results, 2026-12-26

Hosted runs 51877442569 (P1 to P5) and 51877813211 (P6), Linux, 6 job minutes. Commits on `gate/f1428-porous-inlet`, not merged.

| Id | Result | Limit | |
| --- | --- | --- | --- |
| P1 | 1.9e-12 | `<= 1e-6` | met |
| P2 | 0.464 (`simplec`), 0.433 (`simple`) | `>= 0.1` | met |
| P3 | `simplec` 0.96, 0.91, 0.81, **0.78**; `simple` 0.90, 0.85, **0.75**, **0.72** for `P` = 25, 2.5, 0.25, 0.025 | `0.8 to 1.25` | **missed** at the weak end |
| P4 | 1.5e-2 (`simplec`, in the last cells before the outlet; the inlet cells are exact) | `<= 1e-6` | **missed**; with `simple` 2.4e-12 |
| P5 | 2.3e-3 for the packed bed, at the outlet; first cell centre 147.880 against 147.894 exact, 9e-5 low | `<= 1e-6` | **missed** |
| P6 | 5.8e-13 (channel), 2.5e-12 (packed bed); first cell centre 147.8936, exact 147.8936 | `<= 1e-6` | met |

**It is a fault, and its cause is the zero pressure gradient at a face of prescribed velocity into a porous zone.** With the gradient `-K u_n` there, and nothing else changed, the cells beside the inlet are exact. The rest of P4 and P5 is the known gap of SIMPLEC at a fixed-pressure face; `simplec_boundary_compensation = true` closes it (P6). The formula by hand gives the size within 30 %: the pressure of the second cell moves too, which it leaves out.

Beside the checks:

- `simple` and `piso` have the fault as `simplec` does (0.43 and 0.48 at `P = 25`); the trial change was made in the steady solver only, and `piso` stayed as it was.
- It does not go away on a finer mesh: the packed bed with 160 cells along has 0.417 in its first cell instead of 0.427.
- Mass is conserved throughout. The pressure at the first cell centre of the packed bed is 0.28 % low (147.476 against 147.894).
- The inlet face shows the pressure of the first cell centre. A pressure drop read there is 1.5 % low with 40 cells, and 1.25 % of that would remain if only the solver's gradient were changed: the written boundary value needs the slope too.
- **A second, separate fault:** where a porous zone begins or ends inside the channel (`P = 25`) the two cells at the edge have 1.44 and 0.57 of the velocity at the entry and 0.56 and 1.27 at the exit, and the pressure drop of the zone is 4.3 % low (478.5 against 500 in the first cell centre). The trial change does not touch it. Cause not examined; presumably the face pressure is interpolated linearly across a kink.

Not tested: a coupled or compressible solver, turbulence, an oblique inlet, an unstructured mesh.

## Proposed repair

An opt-in key for the steady and the PISO/PIMPLE solver: at a face of prescribed, uncoupled velocity beside a cell with a sink `K`, the pressure gradient gets `-K u_n` more, the flux through the face stays prescribed, and the boundary value of the pressure follows the same slope. As a default it would move every case with a porous zone at a prescribed inlet; of the shipped cases that is `packed_bed` alone (its value in `baseline_hashes.rs`), and in the tests the porous cases of `sources.rs`. That list is from reading, not from a run. The edge inside the channel is a separate item.

## Amendment 2, 2026-12-26: the boundary key and a resistance outlet

P6 needs `simplec_boundary_compensation`. Whether that key could be a default was asked with the default of `simplec_wall_compensation`; hosted runs 51904707270 and 51907565807 (Linux) switched it on for every case. No limits were registered; these are observations.

- Of 16 shipped cases 13 change, the fan passage `fan01-passage-upwind` by up to 14 % of its largest velocity (it does not converge either way), `packed_bed` from 16 to 25 iterations. `cases/cavity/adapt_re100.toml` would be refused.
- 21 tests in 15 files fail that pass without it; 118 files pass; 6 files ran out of time and 32 were not run.
- **Two ducts whose outlet pressure follows a resistance curve work today and do not with the key:** `z3_network_outlet_follows_the_lumped_resistance` in `lumped.rs` is not stationary after 6000 iterations, and `z3_default_settings_meet_the_registered_limits_with_the_inflow_lag` and `z3_with_corrected_component_diagonal_meets_the_registered_limits` in `duct_diagnosis.rs` end with an error of 4e43 in the flow rate. The cause was not examined.

## Decision

**A fault**, by the registered rule: P1 and P2 are met. P4 is missed with `simplec` and met with `simple` (2.4e-12), and P6 is met, so the pressure condition is the cause at the inlet and the outlet gap of SIMPLEC the rest. P3 is missed at the weak end; it concerns the formula, not the cause.

Size (actual): done; 0; 0; 0; about 111000

## For the lead: roadmap entries

Status of F-1428: partial, as before. The lead has given the three follow-ups the numbers F-1444, F-1445 and F-1446.

> ADR 1572, 2026-12-26, partial: the cells beside the inlet of the packed bed are a fault, not the norm. A channel that is porous from its inlet on must have plug flow; the first cell is 46 % low with simplec, 43 % with simple and 48 % with piso at K h / U = 25, on any mesh, because the pressure gradient at a face of prescribed velocity is set to zero and leaves out the resistance. With the gradient -K u_n there simple is exact to 2.4e-12. The cells at the edge of a porous zone inside the channel have a second fault. No solver code changes.

> The acceptance is met. Partial only by the registered rule of ADR 1565 (row F3: the packed bed stops after 14 iterations instead of 16 with the norm balance). Open: the default of solver.simplec_wall_compensation, prepared for the maintainer.

> **The pressure gradient at an inlet into a porous zone holds the resistance** (deps F-1428). Every limit not stated here is registered in the ADR before the run. Measured in ADR 1572: at a face of prescribed velocity beside a cell with a resistance K the pressure gradient is set to zero, and the first cell is low by about (P/2)/(1+P), P = K h / U. With an opt-in key a channel that is porous from its inlet on has the exact plug flow in every cell to 1e-6 with simple, simplec, piso and pimple, and the pressure drop read at the inlet face is right too. Quadratic and direction-dependent resistance and an oblique inlet are included or refused by name. Without the key every case keeps its bits.

> **The cells at the edge of a porous zone inside a channel** (deps F-1428). Every limit not stated here is registered in the ADR before the run. Measured in ADR 1572: in a channel with a porous zone that begins and ends inside it, K h / U = 25, the two cells at the entry have 1.44 and 0.57 of the velocity and those at the exit 0.56 and 1.27, and the pressure drop of the zone is 4.3 % low, where plug flow is exact. The cause is named and shown by a control that removes only it. Then an opt-in repair brings every cell to 1e-6 of the plug flow, or it is shown why it cannot. Defaults keep their bits.

> **Why a duct with a resistance outlet blows up with simplec_boundary_compensation** (deps F-1428). Every limit not stated here is registered in the ADR before the run. Measured in ADR 1572, amendment 2: with solver.simplec_boundary_compensation = true the duct of z3_network_outlet_follows_the_lumped_resistance (lumped.rs) no longer settles in 6000 iterations, and that of the two z3 tests of duct_diagnosis.rs, which settle today, ends with an error of 4e43 in the flow rate. The cause is named and shown by a control that removes only it. The list of the tests, records and shipped cases that the key would move as a default is completed, each by name; 21 tests in 15 files are known, 6 files ran out of time and 32 were not run. No default changes.
