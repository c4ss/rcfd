# ADR 1641: F-1536 registration: gas properties by composition and temperature in the gas-exchange pipes

Status: **REGISTERED 2026-12-27, written before any code of F-1536 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1536-gas-by-composition-and-temperature.md` ([the brief](briefs/f1536-gas-by-composition-and-temperature.md)). Rules: `docs/process/agent-rules.md`, version 10. It continues [ADR 1629](1629-f1512-registration-a-network-of-gas-exchange-pipes.md), section "Open questions", number 1.

Size (agent): done; 0; 0; 1; 121175

## What it is for

The pipes of ADR 1629 have one gamma for fresh air and burnt gas. In burnt gas at 900 K their waves run 3.65 % too fast, at 1200 K 4.5 % (closed form, "Arithmetic" below). Exhaust tuning cannot be trusted with that. And the cylinder of F-1525 has its own gas, so that every flow through a valve would have to be converted.

## Sources that were read

| Source | Place | Used for |
|---|---|---|
| P. C. Ma, Y. Lv, M. Ihme, "Numerical methods to prevent pressure oscillations in transcritical flows", arXiv:1704.02637v2 | Eqs. (5) to (11); section 4.1 with Figure 3 | why a conservative scheme makes false pressure at a contact; the double-flux method, extended from Abgrall and Karni (2001) and Billet and Abgrall (2003), which I have not read; its energy error: first order in the cell size for a sharp contact; mass and momentum conserved |
| arXiv:2411.13324v1, "An efficient, adaptive solver for accurate simulation of multicomponent shock-interface problems for thermally perfect species" | sections 1, 3.1 and 4 | the same method for gases with cp(T); its warning that strong shocks need a conservative scheme |
| B. J. McBride, S. Gordon, M. A. Reno, NASA TM-4513 (1993), ntrs.nasa.gov/citations/19940013151 | Table II, printed pages 19 (CO2), 32 (H2O), 39 (N2), 42 (O2) | heat capacities of the test gases |
| NACA Report 1135 (1953) | as in ADR 1629 | isentropic relations |
| the repository | ADR 1629, `pipe1d.rs`, `pipe_network.rs`, `riemann.rs`; `crates/rcfd-engine/src/gas.rs` on the branch `engine-cycle` | what is generalised; the gas of the cylinder |

No engine-simulation program and no documentation of one was used.

## Design

**D1, one gas for cylinder and pipe.** Agreed with the agent of F-1525 on 2026-12-27. The gas of `crates/rcfd-engine/src/gas.rs`, D3 of ADR 1630, moves to `crates/rcfd-core/src/gas.rs` with its functions and results: constant R, cp(T) of degree 4 in two ranges, enthalpy zero at 298.15 K. When both branches are on main, `rcfd-engine` replaces its file by a `pub use`. New beside it:

- `Mixture`: a list of gases, the carrier first, then one for each carried mass fraction in the same order; in an engine 0 is the fresh charge and 1 the burnt gas. The mixture at a composition is again a `Gas`, the mean by mass. A list of the carrier alone means that the carried species do not change the gas.
- `Gas::tangent(T)`: cp and `s = h - cp T` at T, and the slope of cp.
- `Gas::counted_from(T)`: another zero of the enthalpy. Only the constant `PipeGas` uses it, which counts `cp T` from 0 K as before.

**At a valve** the pipe takes and gives mass, the total enthalpy of `Gas::enthalpy` and the mass of each species. Nothing is converted. The heats of formation stay in the cylinder, and the composition in the pipes is frozen.

**D2, the contact.** For a gas with cp(T) the internal energy per mass near a state is `e = G p/rho + s`, `G = 1/(gamma - 1) = cv/R`, both taken at the temperature and composition there. A conservative scheme mixes two gases in a cell and finds the pressure from the sum of their energies, which is not the pressure they had. Method: **double flux** (Ma, Lv and Ihme, Eqs. 9 to 11). Each cell keeps its own `G` and `s` during a whole step, for both stages. The energy flux through a face is worked out twice, once with the values of each neighbour, and the pressure of the cell follows from its own frozen relation. After the step `G` and `s` are taken again from the new pressure, density and composition, and the energy of the cell is set to that of the gas.

*Consequences.* Mass, momentum and species are conserved to rounding: their fluxes are single, since the wave speeds of the HLLC flux use the speed of sound of each side. **Energy is not conserved at a contact**, and to second order in the change per step where cp varies in a wave. The loss is of the size of the false pressure it avoids, times the smeared volume. It is not hidden: every pipe adds up the energy its scheme has made (`Pipe::energy_made`, J, negative if lost; `Network::energy_made`), so that energy balances to rounding with this term. With constant properties `G` and `s` never change, both fluxes are the same number and the term is exactly zero.

*The two fluxes cost one.* The HLLC energy flux is linear in the energy per mass of the upstream side K, with the mass flux as factor. So the flux for the cell j is that with the values of K plus `mass flux x ((G_j - G_K) p_K/rho_K + s_j)`.

*Not chosen:* a fully conservative scheme (false pressures up to 8.6 % in a cell between air at 300 K and burnt gas at 1200 K, "Arithmetic"); the transport of `1/(gamma - 1)` beside a conserved energy (then temperature and energy of a cell disagree, and a valve would pass the disagreement on).

**D3, the ends.** The solution of ADR 1629, D5, D7 and D10, with local constants: the wave in the pipe has the gamma of the gas in the end cell; a loss-free nozzle has the gamma at the mean of the total and the critical temperature of the gas that enters it. The temperature behind an inflow follows from the total enthalpy with cp linear in T during the iteration and exactly at the end. The enthalpy that passes is always the exact one. The end cell is served like an inner cell: it gets the energy in its own frozen relation, and the difference goes to `energy_made`. A junction and a plenum mix by the exact enthalpy and energy.

**D4, today's gas.** `PipeGas` stays as the constant gas, and every function that takes it takes a `Mixture` too. There is one code path. Pull request 1507 is not on main, so no released default changes.

## Arithmetic done beforehand

Closed forms only, no pipe was calculated. Burnt gas: complete combustion of CH1.85 in air (3.76 N2 per O2), mass shares CO2 0.20496, H2O 0.07761, N2 0.71743. Air: O2 0.233, N2 0.767. The coefficients of both ranges give the same cp at 1000 K to 1e-8, which confirms the digits read from the scan.

- Burnt gas: R 287.47 J/(kg K); gamma 1.3702 at 300 K, 1.3013 at 900 K, 1.2805 at 1200 K; speed of sound 580.24 m/s at 900 K. gamma 1.4 and R 287.05 give 1.0365 times that at 900 K and 1.0448 times at 1200 K.
- A cell with the volume share a of burnt gas at 1200 K and the rest air at 300 K, one pressure p: the pressure of a conservative scheme is wrong by 1.9, 5.3, 7.9, 8.6 and 4.9 % for a = 0.1, 0.3, 0.5, 0.7 and 0.9. Double flux instead loses 0.05, 0.14, 0.21, 0.24 and 0.16 of p times the cell volume, about 0.95 a (1 - a).
- T1 of ADR 1629 estimates a smearing of 0.009 of the length, 1.8 cells of 200. For a profile of the error function that is `integral a (1 - a) = 1.3` cells, so a contact loses about `1.2 p A dx`.
- The nozzle with D3's constants against the exact isentrope of burnt gas from 400 to 1500 K, pressure ratios 0.98 to 0.4: mass flow off by at most 3e-4.

## Checks

File `crates/rcfd-fv/tests/pipe_gas_f1536.rs`, and unit tests in `crates/rcfd-core/src/gas.rs`. "tolerances" is [tolerances.md](../process/tolerances.md). Air and burnt gas are those of "Arithmetic".

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| E1 | constant gas against the scheme of pull request 1507 written out in the test with the HLLC flux of `riemann.rs`, smooth wave with a carried species in a uniform pipe, 200 steps, before an end is reached: p, T, velocity over the speed of sound, fraction | `<= 1e-12` relative | the lead's limit; tolerances, only rounding | 1e-14 | 100 | code verification |
| E2 | the tests of ADR 1629, unedited, with the constant gas | all pass | the lead's limit | pass | exact | unchanged default output |
| E3 | one constant gas as `PipeGas` and as two equal parts counted from 298.15 K, through a network with junction, plenum, throttle and open end, 500 steps | `<= 1e-10` relative | tolerances, the same discrete problem by two routes (1e-8), tightened | 1e-13 | 1000 | code verification |
| K1 | air at 300 K pushes burnt gas at 1200 K along half a pipe of 200 cells at 1e5 Pa and 50 m/s: p and u at every step, relative to the uniform values | `<= 1e-9` | the lead's limit; tolerances, closed form exact for the discrete problem, as T2 of ADR 1629 | 1e-12 | 1000 | code verification |
| K2 | the same contact comes in as a flow given at the end of one pipe and passes a junction into a second: p and u of both pipes at every step | `<= 1e-6` relative | as K1; the end is iterated | 1e-9 | 1000 | code verification |
| W1 | pulse of amplitude 1e-4 p through 1 m of burnt gas at 900 K in 2.5 mm cells: speed against `sqrt(gamma R T)` of the closed form; control: against 1.4 and 287.05 | `<= 2e-3` relative; `>= 0.03` | tolerances, published value (5e-3), tightened; "Arithmetic" | 2e-4; 0.036 | 10 | solution verification |
| W2 | shock tube of burnt gas at 1200 K, 4e5 and 1e5 Pa, 400 cells: pressure and velocity between the waves against the exact solution, a shock by mass, momentum and energy with cp(T) and an isentropic wave by integration | `<= 1e-2` relative | this scheme is not conservative at a shock (D2), so no closed form can be asked to rounding; 1e-2 is my choice, a third of the error in speed that this item removes | 3e-3 | 3 | solution verification |
| N1 | burnt gas at 1100 K from a volume through a restriction (`a/A` 0.3) into a pipe with an open end, steady, pressure ratios 0.8 and 0.4: mass flow against the exact isentrope | `<= 1e-3` relative | "Arithmetic", the approximation of D3 | 3e-4 | 3 | code verification |
| B1 | closed network with strong differences, fresh and burnt gas, 1000 steps: per step the change of mass and species; that of energy less `energy_made`; energies over the larger of the energy and the sum of p V | `<= 1e-12` | acceptance of F-1512; D2 | 1e-14 | 100 | code verification |
| B2 | pipe with a restriction at each end, the hot side in and out: the same balances less the returned flows, 1000 steps | `<= 1e-12` | as B1 | 1e-14 | 100 | code verification |
| B3 | energy made by the contact of K1 on 100, 200 and 400 cells: size on 200; it falls at each doubling | `<= 3 p A dx` | "Arithmetic" | 1.2 p A dx | 2.5 | solution verification |
| B4 | the three-cylinder pipes of ADR 1629, V3, with fresh and burnt gas, one cycle: energy made over the enthalpy that came in through the exhaust valves | `<= 1 %` | my choice: small beside the 19 % by which the constant cp misses that of burnt gas at 900 K | 0.2 % | 5 | solution verification |
| V1 | time of that cycle with fresh and burnt gas, one thread, best of three; over the time with the constant gas | `<= 2.2 s`; `<= 2` | V3 of ADR 1629; my choice | 1.0 s; 1.5 | 2; 1.3 | unchanged default output |
| R1 | the network of B1 twice: bits | equal | rule 3 | equal | exact | code verification |

The time per cell and stage of V1 is written down beside those of V2 and V3 of pull request 1507, whose hosted run prints them.

**Mutation,** committed: the energy flux for the cell after a face uses the values of the cell before it, which is the conservative scheme. K1 must fail. No scratch-copy mutations, since nothing runs on this machine.

**Decision rule.** Done if every row holds and the mutation is caught; partial otherwise.

## The acceptance

F-1512's proposal drafted an acceptance for this item before it was thought through. It asked for energy conserved to 1e-12 and a contact without false pressure at once, and for equal bits with a constant gas. The scheme cannot give the first two together (Ma, Lv and Ihme, Eq. 8); the lead has since asked for the loss to be named and for equality to rounding. The table above follows the lead.

## Not covered

Everything not covered by ADR 1629. No row compares with a measured pipe or engine. Strong shocks: the scheme is not conservative there, and refining the cells does not remove the error; W2 measures it at a pressure ratio of 4. Dissociation and any change of composition in the pipes. Fuel vapour can be a part of its own, but no check uses one. The case form and the command come with the engine case (ADR 1628, section 6), not here.

## Open questions for the maintainer

None.

## Addendum 1 (2026-12-27): as built, before its first run

Nothing has been run. `cargo clippy` with warnings as errors and `cargo fmt` pass for `rcfd-core` and `rcfd-fv`; the tests run for the first time in the checks of the pull request.

- **Built as designed,** D1 to D4: `crates/rcfd-core/src/gas.rs` (`Gas`, `Tangent`, `Mixture`), and in `pipe1d.rs` the frozen relation of each cell, `face_flux` and `Supply`. `Pipe::new`, `end_flow`, `junction_flows` and `throttle_flows` take a `Mixture` or a `PipeGas`. `EndFlow` has one more field, the static temperature at the end of the pipe.
- **The gas of F-1525** was taken from the branch `engine-cycle`, commit 658b6adc3. Two negated comparisons were rewritten for the lint; they decide the same.
- **For a cylinder:** `y[0]` is the share of burnt gas. The flow through a valve is `mass`, `mass x (Gas::enthalpy + u^2/2)` and `mass x y`. `Totals::energy` counts from the zero of the gas, 298.15 K for a `Mixture`, so it can be negative.
- **E2** shares the arithmetic of the ends with the new code. That the ends give the numbers of pull request 1507 is therefore checked by the limits of ADR 1629 and not by a comparison of numbers; E1 compares the inside of a pipe only.
- **The planted fault of ADR 1629, part 2,** (`pipe_network_f1512.mutation.patch`) applies but no longer compiles, because it divides by `self.gas.gamma`. A build error would pass for a caught fault. The patch divides by 1.4 in the change given to the lead; it is not made here, since existing mutation patches are not edited without approval. That of part 1 applies and compiles as before.
- **Added without a row:** `the_test_gases_are_those_of_the_registration`, `wrong_gases_are_refused` and the unit tests of `gas.rs`.

## Addendum 2 (2026-12-27, before any result was read): the old acceptance, and the planted fault of part 2

**The acceptance that this record replaces.** The follow-up in the proposal of F-1512, as it stands on the branch of pull request 1507, reads in the parts that changed:

> The speed of sound of burnt gas at 900 K agrees with rcfd-reactor to 1e-10 relative. [...] A contact between fresh air at 300 K and burnt gas at 1200 K, carried at uniform pressure and velocity, keeps both within a limit the registration fixes from a published scheme. Mass, energy and species of a closed network stay conserved to 1e-12 relative per step. With one constant pair of properties every bit is as before.

- *The contact and the energy cannot both hold.* A cell that holds two gases after a step at one pressure p needs the energy `rho e` of the mixture at p. The two gases brought the sum of their own energies at p. These differ, because `1/(gamma - 1)` and the zero of the energy are not linear in the masses of the mixture (Ma, Lv and Ihme, Eq. 8). By "Arithmetic" the difference is up to 0.24 p per volume. If the energy is kept, the pressure is wrong by up to 8.6 %; if the pressure is kept, the energy is not. The record keeps the pressure and counts the energy (B1 to B4).
- *Every bit as before* became "to rounding" at the lead's word: a second code path for the constant gas would have to be kept only for that.
- *The comparison with rcfd-reactor* fell away because the gas is that of the cylinder in `rcfd-core`, with coefficients as input. W1 compares with the closed form.

**The planted fault.** `crates/rcfd-fv/tests/pipe_network_f1512.mutation.patch` now divides by 1.4 in place of `self.gas.gamma`. It plants the same fault, enthalpy over gamma in a plenum, since gamma of the gas in J2 is 1.4. The change was approved by the lead under the maintainer's approval of 2026-12-24 for planted faults that do not compile (item 88), which asks that the fault stays the same, that its test is proven to catch it, and that it is listed to the maintainer. Item 88 speaks of faults on main; this one is not on main yet. **Not proven yet:** the hosted check has to show that J2 catches it. This replaces what addendum 1 says about this patch.
