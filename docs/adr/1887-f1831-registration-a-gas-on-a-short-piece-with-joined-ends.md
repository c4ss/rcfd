# ADR 1887: F-1831 registration: a developed flow of a gas on a short piece with joined ends

Status: **REGISTERED 2027-01-02, written before any code of F-1831 and before any run of its checks.** Results go in addenda at the end.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: [f1831-gas-joined-ends](briefs/f1831-gas-joined-ends.md). Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: the main branch.

Size (agent): partial; 0; 0; 0; 110000

## What happens today

With `fluid.density = "ideal_gas"` three things are refused: `physics.body_force`, `zone_sources`, and periodic patches (`mesh.periodic_x`, `mesh.periodic_y`, and any periodic patch of a mesh that is brought). So a developed pipe with a gas needs an inlet and a long mesh, and cannot be compared line by line with the same case at constant density. Reported by a user.

Read in the source, not run: gravity is there and can stand in for the force only in `compressible` mode. In `low_mach` mode the solver takes the mean density off it, since there it is meant for buoyancy, and a driving force would lose nearly all of itself.

## Design

- **D1, the force is per mass.** `physics.body_force` is an acceleration in m/s2 and stays one: a cell gets `rho a`, with its own density and with nothing taken off in either mode. At small density differences both solvers then give the same wall force. It is added to gravity where both are set. The documentation says so.
- **D2, the power of the force.** The force times the velocity enters the energy equation of `compressible` mode together with the friction heat (`energy.viscous_heating`), and neither without it. In a developed flow the two make up the friction heat exactly; one without the other would heat or cool a flow that is in balance. `low_mach` mode takes the friction heat itself and needs no term.
- **D3, the source is in W/m3.** `zone_sources` with `target = "temperature"`, `value` and `value_expression`, goes into the energy equation as it is. `physics.rho` and `physics.cp` play no part; the gas brings its own. At constant density the key has the same unit. `linear_coefficient` and `kind = "fixed_value"` stay refused with a gas, each with words of its own at its key. It adds to `energy.heat_source`.
- **D4, a balance is told.** The result has `energy_balance`: what the sources bring, what leaves through the walls and the openings, the friction heat where it is on, and the rest, in W. Only for runs with D1, D3 or D5, so every earlier result keeps its bytes.
- **D5, joined ends.** Translational periodic pairs, in steady runs. The two faces of a pair are one inner face cut in two: same density, diffusivity and pressure part from the two cells, and mass fluxes that are equal and opposite to rounding. The pressure equation couples them inside the matrix, as at constant density. Momentum, energy, `k` and `omega` take the partner's value of the pass before, as at constant density.
- **D6, the mass.** A piece without an opening keeps its **starting mass**: `fluid.reference_pressure` with the starting temperatures. The pressure follows the temperatures. That is what a closed cavity does today, in both modes. The result names the mass and the settled pressure level. Whoever wants a certain pressure sets the starting temperature near the settled one, or scales `reference_pressure` once; the documentation shows it.
- **D7, no settled state.** With a source and no wall of fixed temperature and no opening the temperature grows for ever. The check warns of it at the source's key.
- **D8, refused with words:** `solver.bulk_velocity`; turned pairs (sectors); moving meshes; runs in time (`pimple`) on joined ends; species and a temperature that falls along the pipe have no key with a gas today and get none. Runs in time are left out because the correction of the old face flux needs the seam of two levels, which a developed steady flow does not.

Two requests: first D1 to D4 and D7, then D5, D6 and D8.

## Checks

N is the number of uniform cells across the height H. For a parabola between two walls these cells give the exact value plus the same offset everywhere, `1/N^2` of the largest value, by hand. So the estimates of F1, S1 and J1 are derived.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| F1 | laminar channel with two openings of equal pressure, a force, one temperature, N = 64, both modes: largest error of `u` in the middle over the largest `u` | 1e-3 | closed form of the continuum | 2.4e-4 | 4 | code verification |
| F2 | closed column of a gas at rest with one temperature, force 1000 m/s2, `compressible`: pressure against `p0 exp(a x / (R T))` with the mass kept | 1e-3 | as F1 | 1e-5 | 100 | code verification |
| F3 | F1: friction of both walls against the force on the mass inside | 1e-6 | closed form, exact for the discrete problem | 1e-8 | 100 | code verification |
| F4 | F1 with `energy.viscous_heating`, walls of fixed temperature, on joined ends, both modes: rise in the middle against `mu U^2 / (3 k)` | 1e-3 | as F1 | 3e-4 | 3 | code verification |
| S1 | gas at rest between two walls of fixed temperature, source over all cells, constant conductivity, N = 64, both modes: temperature against the parabola | 1e-3 | as F1 | 2.4e-4 | 4 | code verification |
| S2 | S1 with the source in half of the cells, once by box and once by expression: `energy_balance` rest over the source, and its source against value times volume | 1e-6 | as F3 | 1e-8 | 100 | code verification |
| J1 | F1 and S1 together on joined ends, 4 cells long, both modes: `u` and temperature | 1e-3 | as F1 | 3e-4 | 3 | code verification |
| J2 | joined ends, walls of 300 K and 600 K: `u` against the integral of `rho(y) a` with `rho` from the linear temperature and the starting mass, and the settled pressure against `M R / integral(dV / T)` | 1e-3 | as F1 | 3e-4 | 3 | code verification |
| J3 | joined ends, walls 0.01 K apart, laminar: mass flow and friction against the same case at constant density | 1e-4 | the density varies by 3e-5 over the height | 3e-5 | 3 | code verification |
| J4 | joined ends, one temperature, SST, `low_mach`: `u`, `k`, `omega` against the same case at constant density | 1e-8 | same discrete problem by two routes | 1e-9 | 10 | code verification |
| J5 | joined ends with a source that varies along the piece, its length 16 cells, and the same piece cut at another place, both modes, laminar; and on slanted cells: `u`, `p`, temperature of the same cells | 1e-8 | as J4 | 1e-9 | 10 | code verification |
| J6 | J1 to J5: mass against the starting mass; sum of the two mass fluxes of every pair over the mass flow; rest of `energy_balance` over the heat that passes | 1e-10; 1e-12; 1e-6 | rounding; rounding; as F3 | 1e-13; 1e-16; 1e-8 | 1000; 1e4; 100 | code verification |
| B1 | `baseline_hashes` untouched; a case with a gas and none of the keys | same bits | rule 3 | equal | exact | unchanged default output |
| R1 | every refusal of D3 and D8 and the warning of D7 | as written | this record | - | - | code verification |
| P1 | planted fault: the force takes the mean density off in `low_mach`; F1 | above 0.5 | negative control of F1 | 1 | 2 | negative control |
| P2 | planted fault: the source divided by `physics.rho physics.cp`; S1 | above 0.5 | negative control of S1 | 1 | 2 | negative control |
| P3 | planted fault: the density at the seam from one side only; J5 | above 1e-6 | negative control of J5 | 1e-4 | 100 | negative control |

Reported without a limit: cells and seconds of a developed pipe with an inlet against the same on joined ends; iterations of both.

**Decision.** Done when all rows are met. A missed row is recorded and the item is partial. If J4 fails only through the lagged partner, the run is continued to a tighter residual before it is judged; the limit stays.

**What could go wrong.** J5 is the row that judges the seam, since a developed flow hides most faults there: nothing varies along it. P3 shows that it sees them. The estimate of J4 is taken from a channel with an inlet ([ADR 1646](1646-f1503-registration-sst-in-the-variable-density-solver.md), 2.6e-10 to 1.0e-9) and may be worse here, since a periodic flow settles slowly.

## Existing tests

Three rows of `crates/rcfd-api/tests/feature_registry_f1109.rs` expect today's refusals: `vd_body_force`, `vd_periodic_x`, `vd_periodic_y`. They cannot stay as they are. Nothing is changed in them before the lead has the maintainer's answer. Proposed: the first row goes; the other two get `solver.algorithm = "pimple"`, where the refusal stays.

## For the lead: roadmap entries

- F-1831, "A developed flow of a gas on a short piece with joined ends": new; partial or done by the rule above.
- Runs in time of a gas on joined ends: an item of its own, if somebody asks.

## Amendment 1 (2027-01-02, before any run)

- **Steady runs only, for the force and the source too.** The case check already refuses `physics.body_force` in a run in time (SV007). Zone sources follow it with words of their own. So D8 holds for all three.
- **Existing tests.** With that, `vd_body_force` need not go: it gets `solver.algorithm = "pimple"` like the two periodic rows, and keeps its path and its words. One planted fault, `feature_registry_f1110.mutation.patch`, has the changed condition `zs_alg` among its lines of context and no longer applies; its own changed line stays. Both belong to the same question.
- **`solver.velocity_correction = "face_flux"`** with a force is refused, since it does nothing where a force is present.
- **D7** goes to the second request with the joined ends.
- **Two rows more, as the lead asks for the comparison in both requests:**

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| F5 | F1 with walls 0.01 K apart, `low_mach`: mass flow and friction against the same case at constant density | 1e-4 | the density varies by 3e-5 over the height | 3e-5 | 3 | code verification |
| S3 | S1 with a rise of 0.01 K, `low_mach`: temperature rise against the same case at constant density with the density and heat capacity of the gas | 1e-4 | as F5 | 1e-6 | 100 | code verification |

- **`bc_kind = "pressure_outlet"`** with a gas stays refused. It is not the plain outlet under another name. Where the flow turns back it sets the velocity along the normal by default, and the plain outlet does not; and its `bc_pressure` is divided by `physics.rho`.

## Amendment 2 (2027-01-02, for the second request, before any run of its code)

- **Base.** The second request stands on the first one and on [ADR 1886](1886-f1830-registration-the-gradient-over-point-neighbours-for-gases.md), which changes the same places.
- **The seam.** One new part, `rcfd_fv::seam`, holds what the plain periodic condition leaves out against an inner face: the cell across as a point of the least-squares gradient, the linear-upwind value, the part of the diffusion across slanted cells, the cell across in the sums of the relaxation and of SIMPLEC, and in the pressure matrix. Only the gas uses it. Every run at constant density, and a gas in time, keeps its operators.
- **J1, a word.** The source of J1 warms the gas by 20 K, so the density is not even and `u` is no parabola. It is compared with the integral of `p / (R T(y)) a`, as in J2.
- **J5, five times.** Besides straight and slanted cells: slanted cells with `solver.linear_upwind_limiter`, with `solver.linear_upwind_gradient = "point_neighbours"`, and with `solver.velocity_correction = "face_flux"` (driven by a source of momentum, since it is refused with the force). Same limit. A limiter switches and may keep a run from settling to 1e-9; that would be a miss of this row and not a reason for another limit.
- **Refused besides D8** on joined ends: `solver.component_diagonal = "per_component"` and `fluid.hydrostatic_init`.
- **D6** is `kept_mass` in the status: `kg` and the mean absolute pressure `pressure_pa`. **D7** is the rule SV340.

## Amendment 3 (2027-01-02, after the first judged run of request 1)

**Missed in that run** (Windows, before the change below):

| Row | Value | Limit |
|---|---|---|
| F3, `compressible` | 4.3e-4 | 1e-6 |
| F5, mass flow | 3.3e-4 | 1e-4 |
| F5, friction | 4.3e-4 | 1e-4 |

F1 in `compressible` was met with 5.8e-4, but its estimate is 2.4e-4. F1 and F3 in `low_mach` were not judged, since the test ended at the first miss. For the same reason P1 showed nothing in that run: F1 fell without the fault too. S1, S2, S3, F2, B1, R1 and P2 were met.

**Cause.** With a force, the solver corrects the cell velocity by quantities of the faces, `Rec(rAU_f (f . S - grad p . S))`, with the momentum coefficient `rAU` interpolated to the face. The momentum equation has `rAU_c Rec(f . S - grad p . S)`, the coefficient of the cell. Where it changes from cell to cell along the force, as in the column at an opening, the two differ, and the run settles off its balance: the residual of the momentum stays at 1.1e-3. A trial in the same channel showed it: the same gas driven by a pressure drop, and the constant density with the force, are right to 1e-7; `fluid.pressure_upwind = "flux"` changes nothing; the error sits at the openings and shrinks with the length of the channel.

**Change.** With `physics.body_force` the correction is `rAU_c Rec(f . S - grad p_old . S) - rAtU_c Rec(grad(p_new - p_old) . S)`. In a settled state the second part vanishes and the first is that of the momentum equation. A column at rest keeps its exact zero. Runs with gravity alone keep the old form and every bit; they have the same error, and F-1847 is the item for it.

**No limit changes.** F3 and F5 stay recorded as missed in the first run and are judged again. Every row now judges each mode for itself, and a planted fault counts as caught only if its test passes without the fault in the same run.

## Amendment 4 (2027-01-02, after the first judged run of request 2)

**Missed in that run** (Linux, before the changes of amendment 3 and of this one). The tests ended at the first miss, so `low_mach` was not judged in F4, J1, J2 and J5.

| Row | Value | Limit |
|---|---|---|
| J1, `compressible`: `u`; temperature | 4.1e-2; 8.2e-1 | 1e-3 |
| J2, `compressible`: `u`; pressure | 7.1e-2; 2.1e-1 | 1e-3 |
| F4, `compressible` | 9.2e-1 | 1e-3 |
| J6, heat, in J1, J2, F4 | 0.60; 2.8; 0.37 | 1e-6 |
| J4: `u`, `k`, `omega` | 1.7e-8; 3.4e-8; 1.1e-8 | 1e-8 |
| J5, `compressible`, straight; slanted; limiter; gradient over points; face fluxes: largest of `u`, `v`, `p`, temperature | 2.5e-6; 2.0e-6; 2.4e-6; 1.9e-6; 1.7e-8 | 1e-8 |

J3, R1, and mass and pairs of J6 were met. P3 showed nothing, since J5 fell without the fault too.

**Cause of J1, J2, F4.** The runs had not settled. Momentum, energy and the turbulence equations took the partner cell across the joined ends from the iteration before. So the flow crossed the piece about once per iteration, and the heat needed as many iterations as the flow makes passes while heat spreads over the height: about 2.5e4 by hand here for every factor e of the error (amendment 5), against the 6000 of the test. J4 and J5 may have the same cause, or that of amendment 3; the next run tells.

**Change.** The partner cell stands in the matrix of these equations, as it did in the one of the pressure. The settled state is the same. Only a gas on joined ends takes this path.

**No limit changes**, and the rows are judged again, each mode for itself. If J4 misses again, its run is continued to a tighter residual as the decision above says.

## Amendment 5 (2027-01-02, before the trial): is the lagged partner the cause?

The case of J1: 4 cells along a piece of 0.0625 m, a source of heat, walls of one temperature. With the partner of the iteration before, the heat goes through the piece once per iteration, which is `L / u_mean` = 0.0625 / 0.667 = 0.094 s. Heat spreads over the height in `H^2 / (pi^2 alpha)` = 2360 s, with `alpha = k / (rho cp)` = 4.3e-5 m2/s. So the error falls by e in 2360 / 0.094 = 2.5e4 iterations. Registered before any of these runs:

| Row | Run | Expected |
|---|---|---|
| L1 | partner lagged, `compressible` and `low_mach`: iterations for a factor e in the heat rest | 2.5e4, within 30 % |
| L2 | partner lagged: temperature error after 6000 iterations | 0.79, within 0.05 |
| L3 | partner in the matrix, both modes: iterations until the heat rest is below 1e-6 of the source | 300 at most |
| L4 | constant density, steady, program of the main branch, the same piece: as L1, if its energy lags too | 2.5e4, within 30 % |
| L5 | lagged, with the tolerances of a user (1e-5): does the run stop as converged, and how wrong is its temperature then | it stops; above 0.5 |
| L6 | a gas without joined ends, program before the change against the program after it: `solution.vtu` | equal bytes |
| L7 | partner in the matrix, 1 and 2 threads, a piece large enough for the solver to share its work: `solution.vtu` | equal bytes |

These are trials on a local machine that show the cause. L6 and L7 are checks with a limit; they are also made in the hosted run.

**L4, made first, since it needs no new build: missed its band, and shows the cause.** The constant-density solver lags too. The heat rest falls by e in 33 200 iterations against the 2.5e4 registered, 33 % more where 30 % was allowed; the estimate took the mean speed for every height. Not registered before, made to settle the question: a piece of twice the length needs 16 600, half as many, as a lagged partner must. `res_T` says little about the rest: it was below 1e-4 after 14 600 iterations with 45 % of the heat missing at the walls, and below 1e-5 after 59 500 with 12 % missing. So a small residual does not show a settled flow where a part of the equation takes its values from the iteration before: each iteration changes little, and there are many to go. This may hold for other lagged parts.

**L1, L2, L5 (a build of this branch with the partner lagged again).** L1 missed its band narrowly: 32 600 to 32 900 iterations in both modes, where 32 500 was the upper edge; the estimate took the mean speed for every height, and L4 shows the same number. L2 met: the temperature error after 6000 iterations is 0.816. L5: the expectation was wrong. With tolerances of 1e-5 the gas run does not stop as converged: after 60 000 iterations `res_T` is still 3e-3, with 11.3 % of the heat missing. So the gas does not call this unsettled run settled, while constant density does (L4).

**L3: the partner in the matrix is the cure.** The heat rest is 8e-7 (`compressible`) and 4e-7 (`low_mach`) of the source after one iteration, where the lagged partner leaves 0.96, and stays below 1.4e-5 and 4e-7 over the next 300. So the lagged partner was the cause of the misses of J1.

**Found on the way: a settled `compressible` run does not stay settled.** Single iterations threw the temperature off, 7e-4 of the heat near iteration 1100 and 34 % at iteration 5084; the next iteration repaired it. A build that printed the linear solves shows why: the energy equation of a settled gas starts at a residual of 4e-11, which is rounding for an enthalpy of 3e5 but above the absolute tolerance of 1e-14. BiCGStab then takes its 500 steps on rounding and can lead away: that solve ended at 4.5e-3, and its result was taken.

## Amendment 6 (2027-01-02, before the run that judges it)

Every solve across joined ends (momentum, energy, pressure) puts its start back where it met no tolerance and its residual did not fall. That residual is formed anew from the result, since the one the solver carries along is an estimate. A start whose own residual is no finite number is not kept, so that a broken system still shows. Nothing else changes, and a gas without joined ends does not pass here. It has the same solvers, none of which keeps its start; whether it has such bursts is asked outside this item. New row, with its limit fixed before the corrected program was built:

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| L8 | J1 over 6000 iterations, both modes: largest heat rest of any iteration after the 300th, over the source | 1e-4 | ten times the largest rest of the first 300 iterations | 1e-5 | 10 | pass/fail |

**L8, L6 and L7, judged with the corrected program (trial on the local machine, both modes): all met.** L8: after the 300th of 6000 iterations the largest heat rest is 4.7e-7 (`compressible`, iteration 4549) and 5.3e-8 (`low_mach`), limit 1e-4. L3 is as before: below 1e-6 after one iteration, and at most 1.4e-5 and 2.8e-8 over the next 300. L6: eight gas cases without joined ends (laminar and SST, SIMPLE and SIMPLEC, channel and box, limited gradients, a given mass flow, and two larger meshes) write equal bytes after 60 iterations with main's solver and with this one. L7: one and two threads write equal bytes in both modes.

Planted fault: the start is not put back. A unit test of that step, with solves made up for it, has to fall; the bursts grow out of rounding and need not show on every system, so L8 is no test of the fault.

Seen and not part of this item: in a channel with straight walls the velocity across and the pressure correction are zero, and `res_u` and `res_p` measure rounding against rounding. Such a run never stops as converged, in the gas and at constant density on the main branch alike, and the gas says "the run has left its solution" about a flow at rest.

## Addendum 1, 2027-01-02: results of request 1

Judged on Windows, commit 9b3b8651d. The tests of the rows, both planted faults, the neighbouring tests with `baseline_hashes`, and clippy ran in one hosted run.

| Row | `compressible` | `low_mach` | Limit |
|---|---|---|---|
| F1 | 2.45e-4 | 2.44e-4 | 1e-3 |
| F2, pressure of the column | 1.4e-9 | not registered | 1e-3 |
| F3 | 1.9e-9 | 3.7e-9 | 1e-6 |
| F5, mass flow and friction | not registered | 5.1e-9, 4.2e-9 | 1e-4 |
| S1 | 2.44e-4 | 2.44e-4 | 1e-3 |
| S2, rest of the heat, largest | 5.4e-8 | 2.1e-9 | 1e-6 |

- F3 and F5, missed in the first run with 4.3e-4, 3.3e-4 and 4.3e-4, are met since amendment 3.
- S3, B1 and the part of R1 that belongs to this request are met. P1 and P2 are caught: without the fault each test passes, with it F1 is off by 1.0 and S1 by 1.0.
- **One existing test falls**, as foreseen: `g2_registry_fires_exactly_where_the_check_refuses` of `feature_registry_f1109.rs`, 235 of 236, since its row `vd_body_force` expects the refusal that this request lifts. With the change proposed above, and the mutation patch of `feature_registry_f1110` brought up to the changed line of the registry, all tests of the registry pass and that planted fault is still caught. Neither is changed here; the maintainer decides.
- F4 and the J rows belong to request 2.
