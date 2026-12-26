# ADR 1582: F-1444 registration: the pressure gradient at an inlet into a porous zone

REGISTERED 2026-12-26, written before any code of F-1444 and before any run of its checks. Brief: `docs/adr/briefs/f1444-porous-inlet.md`. Rules: `docs/process/agent-rules.md`, version 8. Deps: F-1428 ([ADR 1572](1572-f1428-diagnosis-the-cells-beside-an-inlet-into-a-porous-zone.md), pull request 1391).

Read: ADR 1572, 1539, 0102 and 1573; `simple.rs`, `pimple.rs` (step), `pimple/moving.rs` (the prescribed gradient of a moving wall), `pressure.rs`, `pressure_interp.rs`, `sources.rs` of `rcfd-fv` and of `rcfd-api`, `wall_force.rs`, `symmetry_opt.rs`.

## The fault, from ADR 1572

A porous zone is a sink `-K u` in the momentum equation, `K = nu/k + C2 |u|/2`. At a face of prescribed velocity the solver takes `dp/dn = 0`. In plug flow the momentum equation gives `dp/dn = -K u_n` there. The first cell sees half the slope and is low by `(P/2)/(1+P)`, `P = K h / U`.

## Design

**D1, the key.** `solver.porous_inlet_gradient`, a boolean, default `false`, left out of the hash and of the written text at its default.

**D2, the scheme.** At every face of prescribed velocity (not periodic, not empty) whose cell `c` has a sink:

`dp/dn = (what is there today) - K_c u_n`, `u_n` the prescribed velocity along the outward normal.

- The pressure condition gets the slope, so the cell gradient sees `p_f = p_c - K_c u_n d_n`, with `d_n` the distance along the normal.
- The flux through the face stays the prescribed one: what the slope adds in the pressure equation, `gamma_f |S| dp/dn`, goes into `phiHbyA`. That is how the moving wall does it today (`AleStep::add_wall_flux`).
- `K_c` is the sink the solver holds in this iteration, `|u|` in it one iteration old, as in the cells. At the end both are the same.
- A wall with no velocity along its normal gets nothing, and so does a cell without a sink: those faces keep their bits.
- It holds for outflow of prescribed velocity too, by the same line.

By hand: with `u = U` everywhere and `p` linear, every face pressure and every cell gradient on a mesh of right angles is exact, so plug flow solves the discrete equations, graded mesh or not.

**D3, the pressure that is read at the face.** `Simulation::pressure_face_values`, from which the reports and pictures of the boundary pressure come, adds the same slope when the key is on.

**D4, `simplec` needs a second key beside a face of fixed pressure.** There it leaves its flux correction out (ADR 0102); in ADR 1572 that left 1.5e-2 in the last cells and nothing at the inlet. `simplec_boundary_compensation = true` closes it. This key does not switch that one on, because it moves other cases and breaks two ducts (F-1446). The page says so.

**D5, direction.** Every porous zone of a case has one `K` for all directions; there is no direction-dependent one to include. The one part with a direction is the thin `porous_jump` under `[components]`, which acts on faces inside the mesh. `[components]` is refused.

**D6, refused at the key:** algorithms other than `simple`, `simplec`, `piso`, `pimple`; `time_advance = "fractional_step"`; variable density, VOF, `mesh.overset`, `mesh.adapt`, `mesh.sliding`, `[dynamic_mesh]`, `[cosim]`, `[components]`, immersed solids; `pressure_interpolation = "body_force_weighted"` and sources `rotating_frame`, `acceleration`, `actuator_disk`, `lorentz`, which set the wall pressure in their own way; the consistent correctors and `rhie_chow.step_consistent`. They are not tried.

**D7, the warning SV314** without the key: the largest `(P/2)/(1+P)` over the faces of D2, with the start's `K` at the prescribed speed and `h = 2 d_n`, above 5 %. It names the patch, the estimate and the key. **It is built only if no recorded warning of an existing test moves;** otherwise it is left out and the tests are named.

Shared solver files: `simple.rs`, `pimple.rs`, `pressure.rs`.

## Set-ups

**C**: channel 1 m long, 0.1 m high, 40 x 4 cells, porous everywhere, symmetry planes `ymin` and `ymax`, `xmin` fixed at `U = 1`, `xmax` fixed pressure 0, upwind, `nu` 1e-3, `k` 1e-6 (`K = 1000`, `P = 25`). Steady: targets 1e-10, at most 3000 iterations. `piso` and `pimple` (3 outer iterations): `dt` 0.01, 300 steps from `u = U`, `p = 0`. `simplec` with D4's second key.
Exact: `u = (U, 0)`, `p = K U (1 - x)`.
"Error" is the largest component difference of a cell velocity over `U`; "drop" the mean pressure on the face `xmin` against `K U` times the length.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A1 | acceptance | C with the key, the four algorithms: error | each `<= 1e-6` | acceptance | 1e-9 | 1e3 | code verification |
| A2 | acceptance | the same runs: drop, relative | each `<= 1e-6` | acceptance | 1e-9 | 1e3 | code verification |
| A3 | quadratic | C with `C2 = 1000` 1/m beside `k`: error, drop | each `<= 1e-6` | acceptance | 1e-9 | 1e3 | code verification |
| A4 | oblique | C turned by 30 degrees (`mesh.transform`): error, drop | each `<= 1e-6` | acceptance | 1e-8 | 100 | code verification |
| A5 | oblique | C, periodic in y, inlet velocity (1, 0.5), body force (0, `K`/2) that holds the cross flow: error, drop | each `<= 1e-6` | as A1; the exact flow is uniform | 1e-9 | 1e3 | code verification |
| A6 | outflow | C with `xmax` fixed at `U` in place of the pressure: error; pressure between the two faces against `K U` | each `<= 1e-6` | as A1 | 1e-9 | 1e3 | code verification |
| A7 | graded | C with the flow along y, the direction in which the generator can grade, last cell 10 times the first: error, drop | each `<= 1e-6` | as A1 | 1e-9 | 1e3 | code verification |
| A8 | shipped case | `packed_bed` with the two keys: error against 0.15 m/s, drop against Ergun | each `<= 1e-6` | as A1 | 1e-8 | 100 | code verification |
| A9 | the outlet of `simplec` | C, `simplec` with this key alone: error in the 20 cells nearest the inlet | `<= 1e-6` | as A1; D4 | 1e-9 | 1e3 | code verification |
| N | negative control | C without the key, the four algorithms: error | each `>= 0.1` | the negation of A1, five decades off | 0.45 | 4.5 | code verification |
| D1 | default | `baseline_hashes`, unedited | passes | rule 3 | - | exact | unchanged default output |
| D2 | default | C: key absent against `false` written: bits, case hash, text | equal | rule 3 | equal | exact | unchanged default output |
| D3 | nothing to do | key on in a channel without a porous zone, and in one whose zone touches no patch: bits against the default | equal | D2 | equal | exact | unchanged default output |
| L | refusals | every entry of D6 | an error at the key | design | all | exact | code verification |
| W1 | warning | SV314 for C at `P` = 25, 2.5, 0.25: speaks; estimate over the measured error of the first cell | 0.7 to 1.4 | ADR 1572 P3: 0.72 to 0.96, inverted | 1.04 to 1.4 | - | code verification |
| W2 | warning | silent at `P` = 0.05, with the key, and where the zone begins inside the channel | silent | brief | silent | exact | code verification |
| X | counts, pages, recorded warnings | the tests that count or list keys, settings and rules or record warnings; `docs_site`, `case_schema_page`; the pull request's checks | 0 failed | rule 7 | 0 | exact | unchanged default output |

A4 to A7 run with `simple`, `simplec` (both keys) and `piso`.

**Record, no limit:** an inlet that is not at right angles to the cells (a slanted first cell). There `p_f` lacks the part along the face, as at every boundary of this solver, and the flow is not exact; the size is measured if a generator offers such a channel.

**Planted fault**, committed: the slope has the wrong sign. Must fail A1, on `windows-latest` and `ubuntu-24.04`.

Tests: `crates/rcfd-api/tests/porous_inlet_f1444.rs`.

Size (agent): done; 0; 0; 0; 250000

## Decision rule

**done** if every row holds, W1 and W2 only if the warning is built, and the planted fault is caught on both systems. **partial** if A1, A2 and D1 to D3 hold and another row is missed; what it shows is then refused or named. A1 or A2 missed: the key is not offered.

## Not covered

The cells at the edge of a porous zone inside the channel (F-1445). The default stays `false`. What D6 refuses. Turbulence with a porous inlet is neither refused nor tested.

## Results, 2026-12-26

Hosted runs 51915673246, 51916823935, 51919787386 and 51924514134, 66 job minutes. Numbers from Linux; Windows (runs 51919787386 and 51924514134) agrees to 1e-12. "Largest" is over the algorithms of the row.

| Id | Result | Limit | |
| --- | --- | --- | --- |
| A1, A2 | velocity 8.7e-12, drop 6.7e-12, with `simple`, `simplec`, `piso` and `pimple` | `<= 1e-6` | met |
| A3 | 7.9e-12, 7.3e-12 | `<= 1e-6` | met |
| A4 | 1.0e-11, 8.0e-12 | `<= 1e-6` | met |
| A5 | 3.6e-12, 2.5e-12 with `simple` and `simplec`; **not run with `piso`** | `<= 1e-6` | met for the two |
| A6 | 2.0e-11, 8.1e-12 | `<= 1e-6` | met |
| A7 | 1.1e-11, 5.6e-12 | `<= 1e-6` | met |
| A8 | 2.6e-12, 8.1e-13 of 149.7656 m2/s2 | `<= 1e-6` | met |
| A9 | 2.8e-12 (1.7e-2 in the cells before the outlet) | `<= 1e-6` | met |
| N | 0.431 `simple`, 0.461 `simplec`, 0.473 `piso` and `pimple` | `>= 0.1` | met |
| D1, D2, D3 | bits, hash and text equal | equal | met |
| L | 19 cases, each an error at the key | error | met |
| W1 | speaks; ratio 1.02 to 1.12 (`P` = 25), 1.11 to 1.23 (2.5), 1.32 to 1.36 (0.25), **1.47 for `simple` at 0.25** | 0.7 to 1.4 | **missed** once |
| W2 | silent | silent | met |
| X | about 90 test files of `rcfd-api`, 14 of `rcfd-mcp`, 3 of `rcfd-cli`, 3 of `rcfd-workspace`, chosen for porous cases, counts, pages and recorded warnings; what failed on Linux (`sliding_named_interface_f1031`, `shipped_store_adr0748`, whose recorded values hold on Windows only, and files that lacked the `rcfd` program) passes on Windows | 0 failed | met |

The planted fault (slope with the wrong sign) fails A1 with velocity errors of 0.86 to 0.95: caught on `ubuntu-24.04` and `windows-latest`.

Differences from the registration:

- **The key has another name**: `solver.porous_pressure_gradient`, registered as `solver.porous_inlet_gradient`. F-1445 is to give the same key the edges of a zone inside the mesh. The two rows with such a zone, a part of D3 and of W2, passed in all runs above and are not in the committed test, since F-1445 changes them. The runs above were made under the old name; nothing else changed with it.
- **D3 failed in the first run** (`simplec`, last digits). On a symmetry plane the velocity along the normal is about 1e-17 by rounding, and the first form of the code gave such a face a slope. A face now gets one only if its normal velocity is more than 1e-12 of its speed.
- **A5 with `piso` cannot be set up:** the cross flow needs a uniform body force, which rcfd has in the steady solvers only, and the source `acceleration` is refused with the key. `piso` at an angle is covered by A4.
- **W1:** the first run measured the largest error of all cells; the registered measure, the first cell, is used since. The miss does not go away. The estimate is on the high side at a weak resistance, so the warning can speak where the true shortfall is 3.5 %. The formula stays; the miss is an ignored test.
- **D6:** `[mixing_plane]` is refused too. Immersed solids cannot be reached from a case, so there is nothing to refuse.
- The record of a slanted first cell was not made: no generator offers such a channel.

SV314 is built: no recorded warning of an existing test moved.

**Not tested:** turbulence, a mesh read from a file, three dimensions, several porous zones, a zone that covers only a part of the inlet, moving reference frames beside a porous inlet.

## Decision

**partial**, by the registered rule: A1, A2 and D1 to D3 hold, W1 is missed for `simple` at `P = 0.25`, and A5 was not run with `piso`. The goal of the brief is met. The default stays `false`.

Size (actual): done; 0; 0; 0; about 150000

## For the lead: roadmap entries

Status of F-1444: partial.

> ADR 1582, 2026-12-26, partial: new key solver.porous_pressure_gradient (default false, bits kept). At a face of prescribed velocity beside a porous zone the pressure gradient holds the resistance, -K u_n, and the pressure read on the patch follows. A channel that is porous from its inlet on has the exact plug flow to 2e-11 with simple, simplec, piso and pimple, where the first cell was 43 to 47 % too slow; the drop is right to 1e-11. Linear and quadratic resistance, a turned channel, an oblique inflow (steady solvers), a graded mesh and the packed bed are included. simplec beside a face of fixed pressure needs simplec_boundary_compensation too. SV314 names the key where the estimate is above 5 %.

> The goal is met. Missed: the estimate of SV314 is 1.47 times the measured shortfall with simple at K h / U = 0.25 (limit 1.4). Not run: an inflow oblique to the inlet with piso, which has no uniform body force. Not covered: the cells at the edge of a porous zone inside a channel (F-1445) and first cells that are not at right angles to the inlet.
