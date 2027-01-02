# ADR 1693: F-1555 registration: a gas of several species in the variable-density solver

Status: **REGISTERED 2026-12-27, written before any code of F-1555 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1555-gas-species.md` ([the brief](briefs/f1555-gas-species.md)). Rules: `docs/process/agent-rules.md`, version 10. Parent: item 1 of [ADR 1664](1664-f1524-plan-fuel-flame-and-emissions.md). The solver is that of [ADR 0005](0005-variable-density-pressure-based.md) and [ADR 0009](0009-transient-variable-density.md).

Size (agent): done; 0; 0; 0; 400000

## In short

- The gas of this solver has one gas constant and one heat capacity. With species it takes both from the local composition and temperature.
- Mass fractions are carried by the solver's own mass flux, inside its inner loop, so that density, temperature and composition of a step belong together.
- Two pull requests. The first does mixing in closed vessels, from library and case file; it covers the whole acceptance of the item. The second lets gas in and out with a composition of its own and adds viscosity and conductivity of the mixture.
- Compressible mode only. No reaction, no moving mesh.

## Equations

`Y_k` mass fraction, `W_k` molar mass, `R0 = 8.31446261815324 J/(mol K)`, `m` mass flux, `K = |u|^2/2`.

**Gas.** `1/W = sum Y_k/W_k`, `rho = p W/(R0 T)`, `h = sum Y_k h_k(T)`, `cp = sum Y_k cp_k(T)`, `gamma = cp/(cp - R0/W)`. `h_k` and `cp_k` are the polynomials of `rcfd-reactor` (`mech.rs`; form: S4), with the enthalpy of formation in them. `T` follows from `h` by Newton's method; `h` rises with `T`, so the root is unique. Outside the range of a polynomial its `cp` is held at the value of the end and `h` goes on as a straight line; the run says so once, with species, cell and temperature.

**Species.** `d(rho Y_k)/dt + div(m Y_k) + div(J_k) = 0` for all but one. The last, the balance species, is `1 - sum` of the others, in cells and on faces.

**Diffusion.** `J_k = -rho D_k grad Y_k`, and the flux of the balance species is minus the sum of the others (S1, text before Eq. 6). For two species this is Fick's law without approximation. For three or more it is a model, and the balance species should be the most abundant one. The form with mole fractions and a correction velocity (S2, Eqs. 7 to 9) needs a diffusivity for every pair and is left for later. `D_k` is given, or `mu/(rho Sc_k)`.

**Energy.** The total enthalpy `h0 = h + K`, as in ADR 0009, with the flux

    q = -k grad T + sum_k h_k(T) J_k

which is S1, Eq. 2 written out: `grad h = cp grad T + sum h_k grad Y_k`. The solver's operator `(k/cp) grad h` stays as the implicit part; the difference to `q` on each face goes to the right-hand side with the values of the last inner iteration. At convergence the face carries exactly `q`.

**Convection of enthalpy.** The face value is `h0_f = sum Y_kf h_k(T_f) + K_f`, with `Y_kf`, `T_f` and `K_f` from their own schemes; the implicit part is upwind and the rest is explicit. Reason: at one temperature, gases of different heat capacity must stay at one temperature whichever scheme carries the species. S3 (section 3 and conclusion) shows that this holds when `h`, `Y` and `T` are kept consistent and fails when the heat capacity is frozen, and that a jump of `T` **and** composition still gives pressure waves of numerical origin. Those are not removed here.

**Pressure.** `psi = W/(R0 T)` replaces `1/(R T)`; the balance of mass in a closed domain uses it too.

**Order in one inner iteration:** momentum, pressure, species, energy, density. The change that ends the inner loop then includes the largest change of a mass fraction. Euler and BDF2 as today. The accumulation has the form of the other equations of the solver, with the error of continuity taken out, so a uniform composition stays uniform at any tolerance, and mass of a species and energy are kept as well as the inner loop has converged.

**Scheme of the species:** the solver's limited linear scheme (van Leer) by default, since a mass fraction must not leave 0 to 1; the other schemes can be chosen. No clipping: it would make mass.

## Where the code goes

- `rcfd-fv` gets a type for a mixture (molar masses, polynomials as plain numbers) and `VdSettings::mixture`, `None` by default. Every formula with `gas.r` or `gas.cp` goes through one function that knows the cell or face. `rcfd-fv` does not depend on `rcfd-reactor`: `rcfd-api` reads the file with `rcfd-reactor` and hands the numbers over, and G1 compares the two.
- With `None` the present code runs, line by line.
- The feature registry has the entry `vd_scalars`, which reports species with this solver as a conflict. It is narrowed to passive `scalars`; the existing test of it uses a scalar. No committed mutation patch holds that line.

## Keys

| Key | Meaning |
|---|---|
| `species.<name>` | exists. With `fluid.density = "ideal_gas"` the listed species make up the gas; `initial`, `initial_expression`, `diffusivity`, `schmidt`, `remainder` and `boundaries` keep their meaning. One species alone is allowed here |
| `fluid.thermo`, `fluid.thermo_text` | new: thermodynamic data in CHEMKIN layout, as a file or as text; every species must be found in it. Molar masses follow from the elements of the record |
| `initial.temperature_expression` | new: temperature over x, y, z at the start; refused with other solvers. Without it no case file can hold two gases at two temperatures |
| `species.<name>.viscosity`, `species.<name>.conductivity` | new, second pull request |

Fields `<name>` are written like the species of the other solvers. `fluid.gas_constant` and `fluid.gamma` are refused beside species, because they would be ignored.

## The cut

| | First pull request | Second pull request |
|---|---|---|
| Physics | gas, species, energy as above; diffusivity or Schmidt number; viscosity and conductivity as today, the same for every composition | viscosity by Wilke's rule, conductivity by the mean of the two averages (S3, Eqs. 2.15 and 2.16), from one constant value per species |
| Boundaries | walls and symmetry | velocity, mass-flow and stagnation inlets with a composition; pressure outlets with a composition for gas that comes back |
| Runs | transient | transient and steady |
| Of use alone for | two gases that mix in a closed vessel, with heated walls | through-flow |
| Checks | G1 to G12 | G13 to G18 |

## Refused at first

Each with its key and a sentence that names the reason.

| Refused with species | Until |
|---|---|
| moving mesh, sliding mesh, mixing plane, periodic pairs | moving mesh: F-1514; the others are not planned. The refusal names them with species, whatever the solver takes without |
| `fluid.mode = "low_mach"` | a follow-up. Its equation is one for `T`, which does not keep `sum h_k J_k` and a varying `cp` in balance form; it needs an equation of its own |
| `real_gas` | not planned |
| turbulence | the solver refuses it today. F-1503 (branch, not merged) brings eddy diffusivity for a fraction; the later of the two joins them |
| `chemistry.model`, particles, passive `scalars`, `restart` | F-1514; F-1560; not planned; a follow-up |
| an implicit coupling of species, energy and pressure in one matrix | not planned: the inner loop couples them |
| inlets, outlets and steady runs | the second pull request |

## Seams

**Reactions (F-1514): between two time steps.** A reaction acts in each cell at fixed `rho` and fixed internal energy `h - p/rho`. It gives new `Y`, and from them `T`, `p` and `h`. The stored time level is replaced by these values. The accumulation of the energy equation is `rho h0 - p`, which the reaction leaves unchanged, so nothing is lost at the seam, and the heat of reaction is already in `h_k`. No source term is needed. This holds for Euler; BDF2 has two stored levels and needs a thought of its own. The function that replaces the state of a cell is what F-1514 adds.

**Droplets (F-1560): inside the inner iteration.** Per cell a mass rate `S_k` of each species, a force and an enthalpy rate. `sum S_k` enters the pressure equation and the target mass of a closed domain. Because the equations have the error of continuity taken out, each of them gets its source minus its own value times `sum S_k`. The solver has one place per equation where the accumulation is added; the sources belong there. What droplets read is there after a step: `rho`, `T`, `p`, `Y`, viscosity.

Neither gets code here.

## Closed forms

**Box, constant heat capacities.** Two gases, each in half the volume at the same `p0`, `cv_1 = 1.5 R0`, `cv_2 = 3.5 R0` per mole, 300 K and 600 K, molar masses 4 and 44. Equal internal energy: `T = sum n cv T / sum n cv = 5/(1.5/300 + 3.5/600) = 461.538 K`, and `p/p0 = 1/2 (1/300 + 1/600) T = 1.153846`. The pressure rises by 15 percent, so a wrong heat capacity or gas constant shows.

**Box, polynomials.** The same with nitrogen and carbon dioxide records: one equation in `T`, `sum m_k (h_k(T) - R0 T/W_k) = U`, solved in the test by bisection with the functions of `rcfd-reactor`.

**Interdiffusion.** Two gases of any molar masses at one `T` and `p` in a closed tube: the molar density is uniform and the molar mean velocity zero, so `dX/dt = D d2X/dx2` without approximation when `D` is constant, although the mass mean velocity is not zero. `X = 1/2 + a cos(pi x/L) exp(-D pi^2 t/L^2)`. This is my derivation; it needs a uniform pressure, and here `rho u^2/p` is about 1e-7.

**Through-flow.** `m dY/dx = d/dx(rho D dY/dx)` with constant `rho D` (constant `mu/Sc`): `Y = (exp(m x/(rho D)) - 1)/(exp(m L/(rho D)) - 1)`, whatever the density does.

## Checks

"Relative" for enthalpy and energy means divided by `sum m cv T` of the start, since the enthalpy of formation moves the zero. Inner tolerance 1e-12 where a limit is below 1e-7; the tolerance reached is printed.

First pull request:

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| G1 | density; cp and h | 1000 random compositions of five species, 250 to 3500 K, 0.1 to 100 bar: `rho` against `p W/(R0 T)`; `cp`, `h` against `Mechanism::cp_mass`, `h_mass`; `T` from `h` | 1e-12 relative (`h`: to `cp T`) | item | 1e-15; `T` 1e-14 | 100 | code verification |
| G2 | box | constant heat capacities, 2D, 20 x 4 cells, 30 times the longest decay time: `T` and `p` of every cell | 1e-6 relative | item | 1e-9 | 1000 | code verification |
| G3 | box | the same with polynomials of nitrogen and carbon dioxide | 1e-6 relative | item | 1e-9 | 1000 | code verification |
| G4 | mass, energy | G2 and G3, largest over all steps: mass of each species; energy `sum V (rho h0 - p)` | 1e-10; 1e-8 relative | item | 1e-12; 1e-10 | 100 | code verification |
| G5 | uniform | uniform mixture of three species at rest, 50 steps, Euler and BDF2: `Y`, `T`, `p` | 1e-12 relative | item | 1e-14 | 100 | code verification |
| G6 | one species | heated box and a cavity with one hot wall, 40 steps: one species of constant `cp` against today's gas, enthalpy of formation 0 and -13 MJ/kg: `u` (to the sound speed), `T`, `p`, `rho` | 1e-10 relative | item | 1e-12; with -13 MJ/kg 1e-11 | 10 | code verification |
| G7 | keeps every bit | hash of all fields of six short runs without species (compressible, low Mach, real gas; steady, Euler, BDF2), printed on the base commit and on the branch in one hosted run; all existing tests, none edited | equal | item, rule 3 | equal | none | unchanged default output |
| G8 | right, not only conserving | interdiffusion, molar masses 4 and 44, 20, 40 and 80 cells, step with the square of the width | finest 1e-3 of the amplitude; order 2 within 0.5 | tolerance table, closed form of the continuum and order | 5e-4; 2.0 | 2; 0.5 | solution verification |
| G9 | enthalpy carried by diffusion | nitrogen-like gases of equal molar mass and different polynomials, one temperature, composition step in the middle, three species schemes: `T` and `p` stay | 1e-9 relative | tolerance table, closed form exact for the discrete problem | 1e-11 | 100 | code verification |
| G10 | bounds | G2 with van Leer, all steps: every `Y`; their sum | `>= -1e-10`, `<= 1 + 1e-10`; 1e-14 | item, mass of a species; rounding | 0; 1e-16 | | code verification |
| G11 | case file | G2 from a case file against the library; field and unit of each species | 1e-8 relative | tolerance table, two routes | 1e-10 | 100 | code verification |
| G12 | refusals | each row of the refusal table, a species that is not in the data, a gas constant beside species: refused at the named key | all | rule 3 | all | none | code verification |

Second pull request:

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| G13 | through-flow | closed form above, molar masses 4 and 44, 20, 40 and 80 cells, steady | finest 1e-3; order 2 within 0.5 | tolerance table | 4e-4; 2.0 | 2.5; 0.5 | solution verification |
| G14 | uniform | uniform mixture blown through a channel with slip walls: `Y`, `T`, `u`, `p` | 1e-12 relative | item | 1e-14 | 100 | code verification |
| G15 | mass, energy | filling a vessel from an inlet with another gas: change of each species and of the energy against the sum of the boundary fluxes | 1e-10; 1e-8 relative | item | 1e-12; 1e-10 | 100 | code verification |
| G16 | stagnation inlet | static `T`, `p` and speed against `h(T0) = h(T) + K` and `s(T0, p0) = s(T, p)` of `rcfd-reactor`, Mach 0.1 to 0.8 | 1e-9 relative | tolerance table, exact closed form | 1e-12 | 1000 | code verification |
| G17 | mixture rules | viscosity: against `rcfd_core::fluids::wilke`; both: one species alone, and equal species | 1e-12 relative | tolerance table, rounding | 1e-15 | 1000 | code verification |
| G18 | one species, every bit | G6 with inlet and outlet; G7 again | as G6, G7 | item | as G6 | 10 | as G6, G7 |

**Planted fault** (one committed patch per pull request). First: `sum h_k J_k` is left out of the energy flux; G9 must fail. Second: the stagnation inlet uses the constant-`cp` relation; G16 must fail. Two more are run once on a gate branch: the gas constant of the mixture taken with mole for mass fractions (G2 must fail), and the balance species given its own Fickian flux (G4 must fail).

**Cost.** All meshes are small. I expect every test under a minute on a hosted runner; the gate run for G7 and the two extra faults takes about half an hour, most of it building. No test runs on the maintainer's machine.

## Decision

`done` when both pull requests meet every row. After the first the item is `partial`, with inlets and mixture properties open. A row that is missed stays as an ignored test named `known_miss` with its limit unchanged, and the item stays `partial`.

## Sources, each read for what is cited

- S1: Hamon, Day, Minion, arXiv:1801.01201, https://arxiv.org/abs/1801.01201, Eqs. 1 to 6: enthalpy with formation, its equation, the state equation, the species that closes the sum.
- S2: Fillo and others, arXiv:1808.05463, https://arxiv.org/abs/1808.05463, Eqs. 1 to 10: `W` of the mixture, flux by mole fractions, correction velocity.
- S3: Johnson and Kercher, arXiv:1910.10544, https://arxiv.org/abs/1910.10544, Eqs. 2.15, 2.16, 4.3, 4.4, section 4.1, conclusion. It names Wilke and Mathur as the origin of the two rules; I did not read those two papers. The print of 2.15 has the term `i = j` apart, as `wilke` in `rcfd-core` has it with `phi_ii = 1`.
- S4: McBride, Zehe, Gordon, NASA/TP-2002-211556, https://ntrs.nasa.gov/citations/20020085330: only the summary page was read. The polynomials themselves are in `rcfd-reactor` since ADR 0027 and are not changed.

## Not covered

- Thermal diffusion, diffusion by pressure, different diffusivities for every pair, radiation, condensation.
- Diffusivities that change with temperature and pressure. A given `D_k` is a constant; a Schmidt number follows the viscosity. Values from molecular data are in F-1556, which is not merged.
- The numerical pressure waves at a jump of temperature and composition. G2 prints the largest one; no limit.
- Comparison with a measurement. The parts that decide here have closed forms.

## Questions for the lead

1. Compressible mode only: `low_mach` becomes a follow-up. I recommend it; doing both would make a third pull request.
2. Two new keys that the item does not name: `fluid.thermo` (with `fluid.thermo_text`) and `initial.temperature_expression`. I recommend them; the data could instead be read from the keys of `[chemistry]`, but then a case without reactions would need that section.
3. F-1503 changes the energy equation of the same file and is not in this base. I assume F-1555 goes on without it, and the later of the two joins eddy diffusion and species.

Existing tests, goldens and mutation patches edited: none.

## Amendment 1, 2026-12-27, before any code and before any run

The lead answered the three questions: yes to all. Compressible mode only, with `low_mach` in the roadmap proposal; the keys are accepted; F-1555 goes on without F-1503.

**The data file stays inside the project.** `fluid.thermo` names a file, so it gets what `chemistry.thermo` has: the sandbox check of the case when the file is read, and a place in `case_inputs` (`crates/rcfd-api/src/inputs.rs`), the list of input files that a run records and hashes. The table `FILE_KEYS` of F-1603 (branch `set-files-confined`, `crates/rcfd-runner/src/files.rs`) is not in this base. Whichever of F-1555 and F-1603 lands second adds `fluid.thermo` to it.

New row, first pull request:

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| G19 | file key | a sandboxed case whose `fluid.thermo` leads outside is refused at `fluid.thermo`; the same file inside is read, and `case_inputs` lists it under that key | all | rule 3 | all | none | code verification |

**Cost of the coupling.** G2 also prints the inner iterations per step, the largest and the mean, beside those of the same box with the same temperatures, tolerance and step without species. No limit.

**Changed setting of G9.** With equal molar masses at one temperature nothing moves, and then the scheme of the species has nothing to do. G9 therefore starts with a slow swirl of 3 mm/s, free of divergence, between slip walls. Its kinetic energy is 1e-11 of the enthalpy and its pressure 1e-10 of the level, both below the limit, which stays 1e-9. New estimate 2e-10, margin 5.

**Keys that the registration missed.**

- `species.<name>.initial_expression` does not exist today; only passive scalars have it. It is new, and refused with the solvers that do not read it. The balance species has none: it follows by difference, and an `initial` of its own beside an expression of another species is refused.
- `fluid.species_convection`, new: the scheme of the species, from the list of `solver.convection`, `tvd_van_leer` by default; refused without species.
- `fluid.conductivity` must be given with species. Left at 0 it is `mu cp / Pr` with the heat capacity of `fluid.gamma` and `fluid.gas_constant`, which belong to no gas of the case.
- `species.<name>.relax` keeps its meaning. A `source` other than zero is refused here, because mass of a species from nothing would break the balance of mass. `fixed` and `gradient` boundaries of species are refused until the second pull request.

**After the first pull request the item is `partial`**, as the section Decision says: inlets, outlets, steady runs and the properties of the mixture are open, and so is `low_mach`.

**Where F-1503 meets this code.** Read at 72cb41615 (branch `vd-turbulence-2-coupling`), `crates/rcfd-fv/src/varden.rs`. Its part 2 is likely to land first; the second one joins:

| F-1503 | Here | Join |
|---|---|---|
| `solve_energy`: `gamma += heat_faces` (`mu_t/Pr_t`, in units of `k/cp`) | `conductivity_faces`, the one place that gives `k` of a face to the energy flux of a mixture | add `cp_f heat_faces` there |
| no species | `species_diffusion_faces`, the one place that gives `rho D_k` of a face | add `mu_t/Sc_t` there |
| `update_eddy`: Prandtl number from `gas.cp` and `k` | `gas_at`, the one place that gives `cp` and the gas constant of a cell or face | take `cp` from it |
| `heat_flow_out`: `k += gas.cp * heat_faces` | unchanged here | the same |
| energy sources added to the right-hand side in `solve_energy` | `solve_mixture_energy` ends in the same function `add_energy_terms` | add them there or in both |
| `advance`: `closure_change` in the measure of the inner loop | largest change of a mass fraction in the same measure | take the larger |
| fields `closure`, `sources`, `eddy` of the solver; `update_eddy` after `mu_f` in `iterate` | field `y`; `solve_species` before the energy | both |

The diffusive enthalpy flux `sum h_k J_k` is formed in one function, `mixture_flux`, and nowhere else.

## Amendment 2, 2026-12-27, before any run

- `mesh.overset` beside species is refused at its key, with a row in G12.
- `fluid.gas_constant` and `fluid.gamma` are refused only when they differ from their defaults. A case holds its settings with the defaults filled in and is saved with them, so a key at its default cannot be told from one that was not written. `docs/case-schema.md` says so.
- **Open point:** the key `fluid.thermo` in the table `FILE_KEYS` (F-1603, pull request 1536). Whichever of the two lands second adds it, with a test row for an outside path at that key.
- **Open point:** F-1511 (branch `wave-outlet`, ADR 1676) adds `boundaries.<name>.pressure = "wave"`. The refusal of open boundaries beside species knows only `fixed` and `freestream`, and the check of a closed domain might not see such an outlet while the gas is at rest. Whichever of the two lands second adds `wave` to that refusal, with a test row.

## Amendment 3, 2026-12-31, before any run

- The branch took in `main` at b4ba7a6e5. F-1603 is there, so `fluid.thermo` is now in its table `FILE_KEYS`, and G19 has the row that amendment 2 asked for: an entry of `set` that names a file outside the project is refused at `fluid.thermo`. F-1511 is not in `main`; its open point stays.
- `main` brought a limiter for the linear upwind scheme (F-1649) and steps of uneven length on moving meshes (F-1655). Neither reads the gas of several species: the limiter is not used by the species or by the energy of a mixture, and a moving mesh is still refused beside species.
- G7 compares this branch with `main` at b4ba7a6e5 in place of the first base, in two hosted runs in place of one: each prints its hashes.
- The five new keys (`initial.temperature_expression`, `fluid.thermo`, `fluid.thermo_text`, `fluid.species_convection`, `species.<name>.initial_expression`) are left out of the content hash and of the written case text while they hold their defaults, as ADR 0156 D6 and ADR 1109 ask of a key added later. Every earlier case keeps its hash; `case_hashes_w48u` and `w48v_case_hashes` join the hosted run.

## Amendment 4, 2026-12-31, after the first run

**The first run missed four rows.** Hosted run 52963699002, branch at b50c05820. No limit changes.

| Row | First run | Limit |
|---|---|---|
| G4 in G2 | mass of a species 5.1e-7, energy 2.9e-7 | 1e-10, 1e-8 |
| G4 in G3 | 2.9e-8, 3.1e-7 | 1e-10, 1e-8 |
| G5 | T and p 2.1e-10 | 1e-12 |
| G9 | T 7.8e-8, p 7.8e-8 | 1e-9 |

The end states of G2 and G3 were met (T 2.8e-8 and 9.5e-8, p 3.3e-7 and 9.5e-8, limit 1e-6), and so were the rows of `gas_of_species_f1555` that are not named here. G7: the six hashes equal those of `main` at b4ba7a6e5 (run 52962452292).

**Cause 1, the length of the steps.** The box without species stops at the same place: 300 inner iterations in each step, last change 2.5e-8. The pressure is held as an absolute value; its round-off moves gas between cells, and the change of density by that grows with the square of `c dt/h`. In these checks `c dt/h` is 3e4. So the tolerance of 1e-12 cannot be reached with such steps, with or without species. The checks now take shorter ones:

- G2 and G3: diffusivities and conductivity 100 times as large (2e-2 m^2/s, 20 W/(m K)), so that the 30 decay times take 1.6 s; 1600 steps in place of 400. The end state does not depend on them.
- G5: steps of 0.1 ms in place of 10 ms.
- G9: a swirl of 10 mm/s in place of 3 mm/s, 240 steps of 2.5 ms in place of 40 of 50 ms: the same way of the gas.

**Cause 2, a fault of the solver.** A trial with short steps showed an error of mass of 1e-5 that stayed when the inner iterations had converged. The density part of the mass flux of a face, `phid (p' - p*)`, takes `p*` from the side that the flux before the pressure gradient names, and `p'` from the side that the flux of the last iteration names. Where the two signs differ, the pressure equation misses `phid (p_o - p_nb)`, and the mass of the cell is off by it. With several species both now come from the side of the last iteration.

**Found beside it: cold walls and jumps of density.** No row had walls of given temperature. A trial with gas of 3000 K between walls of 400 K diverged in the first step when two gases of molar mass 4 and 44 lay side by side. The density at a face is extrapolated from its cell without a limit (`linear_upwind`), and beside such a wall or jump it can become negative. With several species the extrapolation is now limited (van Leer), and the flux is that density times the volumetric flux at once; the difference to the linear density was a deferred part as large as the flux. New row:

| Check | Quantity | Setting | Limit |
|---|---|---|---|
| G20 | mass of each species; energy against the heat through the walls | the box of G2 with its first diffusivities and conductivity, start at 3000 K, molar masses 4 and 44 side by side, walls at 400 K, 400 steps of 50 us; more than 1 % of the start energy leaves | 1e-10; 1e-8 of the start energy |

One species alone goes the way of the gas without species, as G6 asks. That way keeps the fault of cause 2 and the density without a limit, because a repair changes its bits: a question for the lead.

Every row runs again with the repaired solver.

## Amendment 5, 2026-12-31, after the second run

Hosted run 52975333416. Every row that amendment 4 repeats is within its limit, except the new row G20:

| Row | Second run | Limit |
|---|---|---|
| G20 | mass of a species 6.3e-2, energy 6.1e-2 | 1e-10, 1e-8 |

The inner iterations of G20 do not end: 300 in most steps, with a change of 0.12 left. A trial with the program shows the same from step 45 on, and what helps: with `alpha_u = 0.7` in place of 0.9 every one of the 400 steps ends at 1e-12, after 27 iterations in the mean and 118 at most; with `upwind` for momentum and energy too, with `tvd_van_leer` not in every step. So the velocity needs its under-relaxation here, and the equations themselves are met.

- G20 runs with `alpha_u = 0.7`. Its limits stay. The setting above is recorded as missed.
- A user would have seen nothing of this: an error of 6 percent of the mass, and no word. New warning `species_step_open`, once in a run, when a step of a gas of several species ends with a change of more than 1e-4 left. New row **G21**: a run with one inner iteration per step gives it once, the box of G11 with 300 does not.

A gas without species has the same silent end of a step; a warning there is a question for the lead, because it adds a line to runs of today.

## Amendment 6, 2026-12-31, before the run of amendment 5 was read: the result carries its error

A warning can be overlooked, and the result would still read as sound. So a gas of several species in a closed vessel gives, after every step, the monitors `mass_error` and `energy_error`, and the entry `gas_balance` of the status (`sound`, `mass_error`, `species`, `energy_error`, `open_steps`). Above 1e-4 the reason for the end of the run and the report say that the result is not sound. The energy is balanced with the heat through the walls, for implicit Euler without a heat source or gravity; otherwise it is left out. The limit of 1e-4 is a choice of mine.

G21 becomes: with one inner iteration for each step the warning comes once, the status, the reason and the report say "not sound"; with 300 none of this, and both errors are below 1e-6.

## Amendment 7, 2026-12-31: turbulence beside species is refused by name

Until now only the list of the solver refused a turbulence model here. F-1503 takes that row away for `k_omega_sst` (read at 07d81c2b5), and whichever of the two landed second would have let species and turbulence through together without a word: the energy and the species equations of a mixture have no eddy transport. So `turbulence.model` beside species is now refused by the rules of the species themselves, and G12 has a row for `k_omega_sst` that asks for a text naming the species. A trial merge of the two branches clashes in five files, everywhere because both add lines at one place; both sides stay.

## Addendum 1: results, 2026-12-31

**Runs**, all hosted on Windows. The numbers come from a branch that differs from this one only by a `panic` at the end of each test, which prints what a passing test keeps to itself.

| Run | Commit | What |
|---|---|---|
| 52962452292 | `main` at b4ba7a6e5 | the six hashes of G7 on the base |
| 52963699002 | b50c05820 | first run; missed rows in amendment 4 |
| 52975333416 | 37e674e38 | second run, numbers of all rows; G20 missed (amendment 5) |
| 52979778927 | e05306fd6 | every test, none changed, with the neighbours below |
| 52985173953 | 2b23ae86b, amendment 7 | the same on the last commit of the code |
| 52982417534 | e05306fd6 with the numbers printed | G20, G21 |
| 52978786096 | the committed patch on f21ca0b58 with amendment 5 | the planted fault |
| 52981999127 | the gas constant with mole for mass fractions | the second fault |

| Check | Result | Limit | |
|---|---|---|---|
| G1 | rho 4.4e-16, cp 3.3e-16, h 3.9e-15, T from h 3.3e-15 | 1e-12 | met |
| G2 | T 1.4e-10, p 1.6e-10 | 1e-6 | met |
| G3 | T 6.5e-11, p 8.8e-11 | 1e-6 | met |
| G4 | G2: mass 8.0e-12, energy 1.4e-10; G3: 3.0e-12, 9.3e-11 | 1e-10; 1e-8 | met with the settings of amendment 4; missed before |
| G5 | Y 4.6e-15, T 5.9e-14, p 3.3e-14 | 1e-12 | met with steps of 0.1 ms; missed before |
| G6 | largest of four cases: u/c 8.5e-13, T 6.5e-11, p 4.9e-11, rho 4.1e-11 | 1e-10 | met |
| G7 | six hashes equal to those of the base | equal | met |
| G8 | finest 2.55e-4; orders 1.96, 1.98 | 1e-3; 2 within 0.5 | met |
| G9 | three schemes: T 3.0e-10, p 8.7e-10 at most | 1e-9 | met with the slower swirl of amendment 4, margin small; missed before |
| G10 | Y from 0 to 1 exactly, sum exact | 1e-10; 1e-14 | met |
| G11 | 4.2e-9 at most (helium) | 1e-8 | met |
| G12 | 34 refusals, each at its key | all | met |
| G19 | outside the project refused, inside read | all | met |
| G20 | 70 percent of the start energy leaves; mass 8.0e-11, energy 4.0e-11; every step ends | 1e-10; 1e-8 | met with `alpha_u = 0.7`, the mass with a small margin; missed with 0.9 (6.3e-2, 6.1e-2) |
| G21 | one inner iteration: warned once, mass off by 2.0e-2 and energy by 0.38, "not sound" in status, reason and report; 300: 1.3e-9 and 2.8e-8, none of it | as said | met |

**Neighbours**, green in run 52979778927 and none of them edited: `varden_bits_f1555`, `set_files_f1603`, `case_schema_page`, `variable_density`, `varden_moving_f1504`, `schema_defaults_f834`, `baseline_hashes`; in 52975333416 also `case_hashes_w48u` and `physics_schema`. The pull request runs the rest.

**Faults.** The committed patch, `sum h_k J_k` left out: G9 fails with T 1.07e-1 and p 1.4e-2 (limit 1e-9), as registered; G3, G8 and G11 fail too, G2 does not. The gas constant with mole for mass fractions: G2 fails (density off by 2.3 of its value, T by 0.20, p by 0.63), as registered; G1, G3 and G8 fail too. The third one of the registration, a flux of its own for the balance species, has no effect in these checks: both gases have the same diffusivity there, so its own flux is the difference. It was not run, and no check here would catch that fault with unequal diffusivities.

**Deviations.** Amendments 4 to 7: shorter steps and quicker diffusion in G2 and G3, shorter steps in G5, a slower swirl in G9, G20 and G21 new, turbulence refused by name. No limit changed.

**Not run.** The second pull request, G13 to G18: inlets and outlets with a composition, steady runs, viscosity and conductivity of the mixture. Nothing here was held against a measurement or another program.

**Decision.** The first pull request stands, and the item stays partial.

**Open questions for the maintainer.** Two faults of the gas without species stay as they are, because a repair moves bits of today: the side of `p*` in the pressure equation, which loses mass where the flux changes its sign, and the density at a face without a limit. Which hashes and tests each repair moves is measured apart from this pull request.

**For the lead: roadmap entries.** `docs/roadmap/proposals/1693-F-1555.json`: `partial`, with one new item for `fluid.mode = "low_mach"`.

## Amendment 8, 2026-12-31: the heat through a wall on slanted cells, before the code

**Found** in a trial of F-1682 with cold walls on tetrahedra: the monitor `energy_error` reads 2.9e-2 and the run is called not sound, whatever the tolerance. The equation itself is not at fault. A face whose cell centre does not lie straight before it has a second part in its heat flux, from the temperature gradient along the face (`diffusive_flux`). `heat_flow_out` leaves it out, and the balance and the report of the wall heat use `heat_flow_out`. G20 has a mesh of bricks, where that part is zero.

**Change.** For a gas of several species `heat_flow_out` gives the flux of the energy equation. A gas without species keeps its function and its bits: its energy equation has no such part.

| Id | Quantity | Setting | Metric | Threshold | Source | Mesh | Expected | Rationale |
|---|---|---|---|---|---|---|---|---|
| G21 | energy of a closed box with cold walls | box 0.05 x 0.02 x 0.02 m, N2 and CO2, 1500 K, walls 400 K, 100 steps of 5e-5 s, inner tolerance 1e-10 | energy at the end + heat lost - start, over the thermal energy of the start; heat lost over the same | 1e-7; above 0.01 | first law | tetrahedra of 5 mm | met | the balance has the flux that the equation has |

**Planted fault:** `heat_flow_out` without the second part; G21 must fail.

**Name of the row** (added the same day): G21 is taken already, by the row of amendment 6. The row of amendment 8 is G22 in the test and from here on.

## Amendment 9, 2027-01-02: what main has gained since, before any run of the merged state

`main` has gained a turbulence model, a change of mesh, separate spaces, sources and two keys in this solver. Beside species:

- `turbulence.model` stays refused by name (amendment 7). `dynamic_mesh` is refused, and the library refuses a change of mesh.
- `fluid.convective_diagonal = "kept"` is refused: the equations of the species and of their energy do not hold anything back. One more line in G12.
- `fluid.pressure_upwind` (ADR 1705) is the repair of the pressure equation that amendment 4 made for several species only. The two are now one: several species always take `flux`, and the key has no effect. The open question of Addendum 1 on the side of `p*` is thereby answered by main's key.

No row and no limit changes. The hosted runs of the pull request are made again on the merged state.

**After the merge, 2027-01-02.** The first run of this state, [53230650940](https://github.com/c4ss/rcfd/actions/runs/53230650940), did not compile, so no test ran. The table of files in `rcfd-runner` had gained one row on each side and was counted as 12 in place of 13. By reading, a second error was found in `varden.rs`: a check that had come with `main` asked for the speed of sound without naming the cell. Both are corrected; no row, limit or result changes.

Run [53247602209](https://github.com/c4ss/rcfd/actions/runs/53247602209) (Windows, dc7ba42d3) is green: clippy of the whole workspace and 57 tests in 12 files, `gas_of_species_f1555`, `varden_bits_f1555` and `baseline_hashes` among them. After it `main` was merged once more (#1840, #1846, #1855), with one conflict, in the list of modules; that state has not run yet.
