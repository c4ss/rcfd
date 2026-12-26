# ADR 1588: F-1445 registration: the cells at the edge of a porous zone inside a channel

REGISTERED 2026-12-26, written before any code of F-1445 and before any run of its checks. Brief: `docs/adr/briefs/f1445-porous-edge.md`. Rules: `docs/process/agent-rules.md`, version 8. Deps: F-1444, [ADR 1582](1582-f1444-registration-the-pressure-gradient-at-an-inlet-into-a-porous-zone.md), pull request 1397, on whose branch this one is stacked.

Read: ADR 1572, 1582, 0193; `simple.rs`, `pimple.rs` (step), `pressure.rs`, `pressure_interp.rs`, `lumped.rs` (`FaceJump`) and `geometry.rs` of `rcfd-fv`; `porous_inlet.rs`, `sim/restart.rs` of `rcfd-api`.

## The fault, from ADR 1572

A channel with a porous zone that begins and ends inside it, `P = K h / U = 25`: the two cells at the entry have 1.44 and 0.57 of the velocity, those at the exit 0.56 and 1.27. Plug flow is exact.

## The cause, by hand

In plug flow the pressure is linear in each cell with the slope `-K_c U`, and has a kink at a face between two resistances `K_P` and `K_N`. `w` is the weight of the owner, `d_P = (1 - w) D` and `d_N = w D` the normal distances to the face, `r = V / a_P` of a cell. The kink enters at two places.

1. **The face pressure of the cell gradients.** The solver takes `w p_P + (1 - w) p_N`. The pressure at the kink is higher by `delta = w (1 - w) D (K_N - K_P) u_n`. Both cells get a wrong gradient.
2. **The flux of the pressure equation (Rhie-Chow).** Without its pressure part a cell has `HbyA = U (1 - r K)`. The face needs `interp(HbyA) + r_f K_d U = U`, with `r_f = interp(r)` and `K_d = (1 - w) K_P + w K_N` the mean resistance between the centres. What is missing is `g U`, `g = r_f K_d - interp(r K)`: the product of two means in place of the mean of the product.

Both vanish where `K_P = K_N`. So a zone that fills the channel has no such error, and at an inlet of ADR 1582 there is only the first.

## Design

**D1, the key.** `solver.porous_pressure_gradient`, the key of ADR 1582, now for the edges too. There is no second key: the slope `-K u_n` is the same thing at both places. Default `false`, bits kept.

**D2, the face pressure.** `delta` with `u_n` from the flux of the face goes into the cell gradient of both cells, as the jump of a fan does. In the steady solver it is relaxed as the pressure is (the stored field of the jump is used for it, and kept in a restart file).

**D3, the flux.** `phi (1 + g) = phiHbyA - gamma lap (p_N - p_P)`: both the flux and the face coefficient of the pressure equation are divided by `1 + g`. It is implicit, and `1 + g = 1 - interp(r K) + r_f K_d > 0` always, since `r K < 1`. `g` takes `rAU` with `simplec` too, because its fixed point is that of `simple`.

**D4, everywhere in the mesh** where two neighbours differ in `K`, so also inside a zone of quadratic resistance where the speed varies.

**D5, settings of the library** say which of the two parts act (`off`, `face pressure`, `flux`, `both`), so that the diagnosis can separate them. The case file has `off` and `both`.

**D6, refused:** as in ADR 1582. `porous_jump` and a fan are steps of the pressure at one face, not kinks, and have their own code (`FaceJump`). An `actuator_disk` or `acceleration` zone has the same kink from a body force; `pressure_interpolation = "body_force_weighted"` (ADR 0193) is its repair. Neither shares this code; they stay out.

**D7, the warning SV314** without the key speaks for an edge too: `(P/2)/(1+P)` with `P = |K_N - K_P| h / |u_n|`, `h` twice the distance from the face to the centre on the side of the greater resistance, `u_n` from the start velocity; above 5 %. **It is extended only if no recorded warning of an existing test moves;** otherwise the tests are named and it is left out.

Shared solver files: `simple.rs`, `pimple.rs`, `pressure.rs`.

## Set-ups

**E**: the channel of ADR 1582 (1 m by 0.1 m, 40 x 4 cells, `U = 1` at `xmin`, pressure 0 at `xmax`, `nu` 1e-3, upwind, symmetry planes), porous only in `0.3 < x < 0.7`, `K = 1000`. Same targets, iterations and time steps as there; `simplec` with `simplec_boundary_compensation = true`.
Exact: `u = (U, 0)`; the pressure at `xmin` is `K U` times 0.4 m.
"Error" is the largest component difference of a cell velocity over `U`; "drop" the mean pressure on the face `xmin` against the exact one, relative.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| S1 | fault | E without the key, `simple`, `simplec`, `piso`: error | each `>= 0.1` | ADR 1572 | 0.44 | 4 | code verification |
| S2 | cause | E with the face pressure alone, `simple`: error | `>= 1e-2` | the flux part is then left | not known | - | code verification |
| S3 | cause | E with the flux alone, `simple`: error | `>= 1e-2` | the gradient part is then left | not known | - | code verification |
| A1 | acceptance | E with the key, `simple`, `simplec`, `piso`, `pimple`: error, drop | each `<= 1e-6` | acceptance | 1e-9 | 1e3 | code verification |
| A2 | two resistances | `K = 1000` for `0.3 < x < 0.5`, 200 for `0.5 < x < 0.7`: error, drop | each `<= 1e-6` | brief | 1e-9 | 1e3 | code verification |
| A3 | graded | E along y, last cell 10 times the first, the edges at the cell faces nearest 0.3 and 0.7: error, drop | each `<= 1e-6` | brief | 1e-9 | 1e3 | code verification |
| A4 | quadratic | E with `C2 = 1000` 1/m: error, drop | each `<= 1e-6` | brief | 1e-9 | 1e3 | code verification |
| A5 | turned | E turned by 30 degrees: error, drop | each `<= 1e-6` | brief | 1e-8 | 100 | code verification |
| A6 | with the inlet | the zone from the inlet to `x = 0.5`, and from `x = 0.5` to the outlet: error, drop | each `<= 1e-6` | ADR 1582 and A1 | 1e-9 | 1e3 | code verification |
| A7 | strong | E with `K = 1e5` (`P = 2500`), `simple` and `simplec`: error | each `<= 1e-6` | D3 is implicit | 1e-8 | 100 | code verification |
| B1 | not a plug flow | the zone fills the lower half of the channel only, `simple` and `piso`: the run ends without a failure, and the largest velocity difference between 80 x 8 cells and 40 x 4 cells averaged is not greater with the key than without | finite; ratio `<= 1` | the repair must not harm a flow with cross flow | 0.7 | 1.4 | code verification |
| D1 | default | `baseline_hashes`, unedited | passes | rule 3 | - | exact | unchanged default output |
| D2 | default | E: key absent against `false`: bits | equal | rule 3 | equal | exact | unchanged default output |
| D3 | nothing to do | key on without a porous zone: bits against the default | equal | D4 | equal | exact | unchanged default output |
| R | restart | E with the key, `simple`: 20 iterations, restart file, 20 more, against 40 | equal bits | D2 | equal | exact | code verification |
| W1 | warning, if built | SV314 for E at `P = 25`: names the edge; estimate over the measured shortfall of the porous cell | 0.7 to 1.4 | D7 | 1.1 | 1.3 | code verification |
| W2 | warning, if built | silent with the key and at `P = 0.05` | silent | D7 | silent | exact | code verification |
| X | counts, pages, recorded warnings | as in ADR 1582, and the tests of ADR 1582 itself except its row W2 "zone begins inside" if D7 is built; the pull request's checks | 0 failed | rule 7 | 0 | exact | unchanged default output |

A2 to A6 run with `simple`, `simplec` and `piso`.

**Record, no limit:** the iterations with and without the key; W1 at `P = 2.5`.

**Planted fault**, committed: the face pressure moves to the wrong side (`delta` with the other sign). Must fail A1, on `windows-latest` and `ubuntu-24.04`.

Tests: `crates/rcfd-api/tests/porous_edge_f1445.rs`; S2 and S3 in `crates/rcfd-fv/tests/porous_edge_f1445.rs`.

Size (agent): done; 0; 0; 0; 250000

## Decision rule

**done** if every row holds, W1 and W2 only if the warning is built, and the planted fault is caught on both systems. **partial** if S1 to S3, A1 and D1 to D3 hold and another row is missed; what it shows is then refused or named. A1 missed: the edge is not given to the key, and the reason is written down.

## Not covered

An edge that lies on a periodic seam (the two cells are joined through the patch, not by a face). A kink on a mesh that is not at right angles: `delta` takes normal distances only. What D6 refuses. Turbulence. The default stays `false`.

## Amendment 1, 2026-12-26, after the first run (51929931554) and before the next

First run, Linux: S1, A1 to A4, A6, A7, D2, D3, W1 and W2 hold. Not in order:

- **S2, S3 and A5** used the library with its own default `component_diagonal = false`, which leaves an error at a symmetry plane whatever the porous zone does (7e-2 with both parts). The case file has `corrected` as its default. The two tests now set it. No limit changes.
- **R failed**, a fault of the code: the new run did not ask for the stored steps, since it had none itself. Repaired.
- **B1 is missed**: 0.2251 with the key against 0.2241 without, `simple`, ratio 1.004. The limit stays and the miss stands. It takes the largest difference of two coarse meshes, which may lie where the flow bends into the free half and not at the edge of the zone. B2 is registered to say more:

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| B2 | not a plug flow | the set-up of B1, `simple`: root mean square of the velocity difference of 40 x 4 and of 80 x 8 cells from the averaged 320 x 32, with the key against without; against the fine run with the key and against the one without | each ratio `<= 1` | the repair must bring a flow with cross flow closer to the fine mesh | 0.8 | 1.25 | code verification |

## Results, 2026-12-26

Hosted runs 51929931554 and 51931299436 (Linux) and 51932655259 (Windows; its Linux job was cancelled while it waited for a runner), 41 job minutes. Linux and Windows agree; the greater value is given.

| Id | Result | Limit | |
| --- | --- | --- | --- |
| S1 | 0.409 `simple`, 0.438 `simplec`, 0.717 `piso` | `>= 0.1` | met |
| S2 | 4.59 | `>= 1e-2` | met |
| S3 | 4.07 | `>= 1e-2` | met |
| A1 | velocity 1.1e-11, drop 5.9e-12, four algorithms | `<= 1e-6` | met |
| A2 | 4.5e-11, 4.8e-12 | `<= 1e-6` | met |
| A3 | 2.8e-11, 4.1e-12 | `<= 1e-6` | met |
| A4 | 1.8e-11, 8.5e-12 | `<= 1e-6` | met |
| A5 | 2.2e-11, 3.3e-12, library level: a case file has no zone at an angle | `<= 1e-6` | met |
| A6 | 1.2e-11, 6.4e-12 | `<= 1e-6` | met |
| A7 | 2.7e-11 `simple`, 4.7e-8 `simplec` | `<= 1e-6` | met |
| B1 | ratio **1.004** `simple`, 0.990 `piso` | `<= 1` | **missed** for `simple` |
| B2 | ratios 0.951, 0.946 (40 x 4), 0.909, 0.897 (80 x 8) | `<= 1` | met |
| D1, D2, D3 | equal | equal | met |
| R | equal bits | equal | met |
| W1 | 1.18 `simple`, 1.10 `simplec` and `piso` | 0.7 to 1.4 | met |
| W2 | silent | silent | met |
| X | Windows: 14 test files of `rcfd-mcp`, 3 of `rcfd-cli`, 3 of `rcfd-workspace`, `sliding_named_interface_f1031` and `porous_inlet_f1444` pass. The files of `rcfd-api` that count or record warnings run in the pull request's check on `ubuntu-24.04` | 0 failed | met on Windows; Linux: the pull request's check |

The planted fault fails A1 with velocity errors of 7 to 10: caught on `windows-latest`; on `ubuntu-24.04` the pull request's check runs it.

**Record.** At `P = 2.5` the estimate of SV314 at an edge is 1.56 to 1.68 times the measured shortfall: too high at a weak resistance, as at an inlet.

## Why either half alone makes it worse

The two cells at the entry, `simple`, deviation of the velocity from the plug flow:

| | free cell, `P = 25` | porous cell | free cell, `P = 2.5` | porous cell |
| --- | --- | --- | --- | --- |
| nothing repaired | +0.404 | -0.402 | +0.210 | -0.189 |
| face pressure alone (the flux error is left) | -3.667 | -0.264 | -0.192 | -0.093 |
| flux alone (the face pressure error is left) | +4.071 | -0.138 | +0.403 | -0.096 |
| sum of the two lines above | +0.404 | -0.402 | +0.211 | -0.189 |

The errors of the two causes add up, in every column to the last digit but one. In the free cell they have opposite signs and nearly cancel; in the porous cell both slow the flow.

By hand: with the linear face pressure the gradient of the free cell is that of a cell with a quarter of the resistance, `-K U / 4`, though the cell has none, and speeds it up. The flux error asks the pressure equation for a smaller step between the two cells, and that slows the free cell. Both grow with `P`, since the free cell answers a pressure error with `1/a` and has no resistance to hold it. The step of the pressure between the two cells shows it: 0.085 of the exact one with nothing repaired, 0.249 and 0.836 with one half, 1.000 with both.

So a repair of one half is no step on the way, and the case file offers both or none. At `P = 2.5` the face pressure alone is a little better than nothing (0.194 against 0.212); the statement holds for strong resistances.

## Differences from the registration

- S2, S3 and A5, R and B1: see amendment 1. B1 is an ignored test with its limit.
- SV314 is silent now where the key would be refused, at an inlet too; before, it named a key that could not be set.
- `porous_jump`, a fan, `actuator_disk` and `acceleration` stay out by D6: they share no code with this.

**Not covered, besides the registered list:** the estimate of the pressure lag and `corrector_control = "adaptive"` do not know the changed flux. Three dimensions, turbulence, a mesh from a file and a moving reference frame at the edge were not run.

## Decision

**partial**, by the registered rule: S1 to S3, A1 and D1 to D3 hold, B1 is missed for `simple`. The goal of the brief is met: the cause is named, shown by the controls, and the repair is exact. The key covers the inlet and the edges; its default stays `false`.

Size (actual): done; 0; 0; 0; about 200000

## For the lead: roadmap entries

Status of F-1445: partial.

> ADR 1588, 2026-12-26, partial: the key solver.porous_pressure_gradient (default false, bits kept) now also acts where a porous zone begins or ends inside the mesh and between two zones. The pressure has a kink at such a face. The linear face pressure of the cell gradients and the product of means in the Rhie-Chow flux each miss it; the two errors are of opposite sign and nearly cancel, so either repair alone is worse at K h / U = 25 (4.6 and 4.1 of the velocity against 0.41). With both, a zone inside a channel has the exact plug flow to 5e-11 with simple, simplec, piso and pimple, also between two resistances, on a graded mesh, with quadratic resistance, and in a turned channel (library level). SV314 names an edge too.

> The goal is met. Missed: with a zone over half the width and simple, the largest difference between 40 x 4 and 80 x 8 cells is 1.004 times that without the key (limit 1); the root mean square distance from a mesh of 320 x 32 falls by 5 to 10 %. Not covered: an edge on a periodic seam and cells that are not at right angles to the edge.
