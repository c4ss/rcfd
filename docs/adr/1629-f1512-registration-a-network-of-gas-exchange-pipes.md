# ADR 1629: F-1512 registration: a network of gas-exchange pipes

Status: **REGISTERED 2026-12-27, written before any code of F-1512 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1512-gas-exchange-pipe-network.md` ([the brief](briefs/f1512-gas-exchange-pipe-network.md)). Rules: `docs/process/agent-rules.md`, version 10. The item is candidate E19 of [ADR 1220](1220-engine-milestone-scoping-record.md).

Size (agent): partial; 0; 0; 1; 104867

## What it is for

The pressure waves in the intake and exhaust pipes decide how well a cylinder fills at low speed. A model of one dimension per pipe follows them in seconds. It is the part that a complete engine model, a later item, attaches its cylinders to.

## The cut

One registration, three pull requests. **Part 1: one pipe with its two ends.** Part 2: the network, with junctions, plenums and a throttle between pipes. Part 3: the case form and the command. All limits of the acceptance are fixed here. The item stays partial until part 3.

## Sources that were read

| Source | Place | Used for |
|---|---|---|
| Ames Research Staff, NACA Report 1135 (1953), ntrs.nasa.gov/citations/19930091059 | Eqs. (43) to (45), (79), (80) | isentropic relations, area ratio |
| NASA Glenn, "Mass Flow Choking", grc.nasa.gov/www/k-12/airplane/mflchk.html | Eq. 10 and the choked form | mass flow through an opening |
| S. W. Rienstra and A. Hirschberg, "An Introduction to Acoustics", TU Eindhoven, version of 6 September 2026 | Eqs. (4.55), (4.56); Eq. (6.95) and its footnote 2 | junction; end correction 0.612701 a (no flange), 0.8488 a being the upper bound with a flange |
| R. M. Aarts, arXiv:2612.01816 (2026) | abstract; Eq. (8); the text after it | the unflanged value is 0.612701 a; the 0.6133 a printed by Levine and Schwinger (Phys. Rev. 73 (1948), not read) is 0.1 % too large; flanged 0.8216 a |
| J. M. Cimbala, Penn State ME 420, Lecture 33 | Eqs. (1) to (7) | friction force with the Darcy factor, Fanno flow |
| J. H. Lienhard IV and V, "A Heat Transfer Textbook", version 6.00 | Eq. (7.36) | `St = (f/8) Pr^(-2/3)` |
| R. Abgrall, INRIA RR-2372 (1994), inria-00074304 | abstract | a conservative scheme with two values of gamma makes pressure errors at a contact; see "Not covered" |
| the repository | `crates/rcfd-fv/src/riemann.rs` (HLLC, `ExactRiemann` with the pressure function of a wave), `convection.rs` (`TvdLimiter`), ADR 0061 | flux, limiter, limits for Sod's tube |

The equations of the pipe and the solution at an end are derived below from these. No engine-simulation program and no documentation of one was used.

## Design

**D1, the pipe.** `crates/rcfd-fv/src/pipe1d.rs`. A pipe is a table of positions and inner diameters, linear in between, and a number of equal cells. The volume of a cell is that of its cone pieces, exactly. The unknowns are the mass, momentum, total energy and carried species of each cell:

`d(U V)/dt = F_left A_left - F_right A_right + S`, `S = (0, p (A_right - A_left) - (f/D)(rho u |u|/2) V, q P dx)`.

`f` is the Darcy factor, `P = 4 V/(D dx)` the wetted perimeter. Friction does no work on the total energy. Fluid at rest under a uniform pressure stays at rest, because the pressure term of the source is the difference of the two face terms.

**D2, order.** Limited linear reconstruction of density, velocity and pressure with van Leer's limiter, the HLLC flux of `riemann.rs`, and the two-stage strong-stability-preserving Runge-Kutta scheme. The cell at an end has one neighbour; it takes the smaller (minmod) of the difference to it and of the next difference, and none where density or pressure would fall below half of the cell's.

**D3, friction and heat.** `f` is a number per pipe. The wall takes up `q = St rho |u| cp (Tw - T0)` with the analogy above. The driving temperature is the total temperature, that is a recovery factor of 1. For turbulent air the factor is nearer 0.9, which matters above about Mach 0.3; this is an assumption of the model.

**D4, species.** Mass fractions of any number of carried species; the rest of the gas is the carrier, so the sum is 1 by construction. The species flux is the mass flux times the fraction on the upstream side. With the limiter and a convective Courant number below 1/2 the new fraction is a mean of old ones, so it stays between them. In the end cells the fraction is taken as constant.

**D5, the end.** One function serves the open end, the closed end, the throttle to a volume and, later, the valve of a cylinder. It gets the state of the gas at the end of the pipe, the pipe area `A`, an effective open area `a <= A` (geometric area times discharge coefficient) and the volume outside: pressure, temperature, mass fractions. It returns the flow of mass, total enthalpy and species into the pipe and the force on the end. The unknown is the static pressure `p1` at the end of the pipe.

- A wave runs from the end into the pipe. It ties the velocity out of the pipe to `p1`: `u1 = u - f(p1)` with the pressure function of the exact Riemann solution (a shock above the pressure of the pipe, an isentropic wave below).
- The pressure `pc` where `u1 = 0` decides the direction: outward if `pc` is above the pressure outside, inward if below, no flow if equal or if `a = 0`.
- Outward: the gas expands without loss from state 1 to the opening, where its pressure is that outside, or it is choked there. The mass flow through `a` with the total pressure and temperature of state 1 equals `rho1 u1 A`.
- Inward: the gas expands without loss from the volume to the opening, where the pressure is `p1`, or it is choked. Its kinetic energy is not recovered. The total temperature is that of the volume, so `cp T1 + u1^2/2 = cp Tv`, and the mass flows are equal. The Mach number of state 1 is at most 1.
- In both cases the difference of the two mass flows changes sign between `pc` and a pressure known in advance, so a bracketed iteration always ends. With `a = A` it gives the pressure outside for a subsonic outflow and a loss-free inlet for an inflow.

The flows of both stages are averaged and returned with each step, so that what the pipe gains is what the volume gave, to rounding.

**D6, end correction.** An open end reflects at a point outside the pipe. The pipe is lengthened by `0.612701 a` without a flange or `0.8216 a` with one, at the caller's request, and the plain ends reflect at the end itself. With mean flow the correction is smaller; the model does not know that.

**D7, the network (part 2).** A volume holds mass, energy and species, is fed by the flows of D5, and is advanced in the same two stages. A junction has no volume: all its ends have one static pressure (Eq. 4.56), the masses sum to zero, and the gas leaving it has the mean total enthalpy and composition of the gas entering. The last flow is set as the negative sum of the others. A throttle between two pipes solves D5 on both sides with one mass flow.

**D8, the case form (part 3).** A file with pipes, nodes and probes, and a command that writes pressure over time. No tool is added to the MCP server.

**D9, one gas.** gamma and R are constant and the same for fresh air and burnt gas in part 1. See the open question.

## Checks

Files: part 1 `crates/rcfd-fv/tests/pipe1d_f1512.rs`. "tolerances" is [tolerances.md](../process/tolerances.md).

| Id | Part | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| S1 | 1 | Sod's tube, 100 to 800 cells, against `ExactRiemann` averaged over cells: L1 at 800 of density; of velocity and pressure; order of the density error from 400 to 800; every error falls at each doubling | `<= 2.5e-3`; `<= 3.0e-3`; 0.6 to 1.5 | ADR 0061, B3 and B5 | 1.1e-3 (ADR 0061 with three stages); 1.0 | 2.3 | code verification |
| S2 | 1 | steady flow without loss through a pipe with a throat (diameter 40, 34, 40 mm), outside 1.1e5 and 1.0e5 Pa: L1 of pressure against NACA 1135 on 50, 100, 200 cells: order of the last two; error on 200 relative to the pressure outside | 1.5 to 2.5; `<= 1e-3` | tolerances, order of accuracy and closed form in the continuum | 1.9; 2e-4 | 5 | solution verification |
| C1 | 1 | closed pipe with area change, friction and a strong wave: change of mass, energy and species in each of 1000 steps, relative to the total | `<= 1e-12` | the acceptance | 1e-15 | 1000 | code verification |
| C2 | 1 | the same with two restrictions: change minus the returned flows | `<= 1e-12` | the acceptance | 1e-15 | 1000 | code verification |
| C3 | 1 | gas at rest in a closed pipe with area change, 1000 steps: largest velocity over the speed of sound | `<= 1e-12` | tolerances, only rounding | 1e-14 | 100 | code verification |
| R1 | 1 | closed-open pipe, 100 cells, first mode of amplitude 1e-3: frequency against c/(4L) | `<= 1 %` | the acceptance | 0.05 % | 20 | code verification |
| R2 | 1 | open-open pipe: against c/(2L) | `<= 1 %` | the acceptance | 0.05 % | 20 | code verification |
| R3 | 1 | closed-open pipe of 0.5 m and radius 20 mm with the unflanged correction: against c/(4(L + 0.612701 a)); against c/(4L) as control | `<= 1 %`; `>= 2 %` | the acceptance; Rienstra and Hirschberg, footnote 2 of Eq. (6.95) | 0.05 %; 2.4 % | 20 | code verification |
| N1 | 1 | flow from a volume through a restriction (`a/A` 0.3) into the pipe and out of its open end, steady: mass flow against NASA's equation at a pressure ratio of 0.8 and, choked, of 0.4 | `<= 1e-6` relative | the acceptance; tolerances, closed form exact for the discrete problem | 1e-10 | 1e4 | code verification |
| N2 | 1 | the same outward: open inlet, restriction at the outlet | `<= 1e-6` relative | as N1 | 1e-10 | 1e4 | code verification |
| F1 | 1 | adiabatic pipe, `f L/D = 1`, steady: Fanno's relation, Eq. (6) of Lecture 33, between the first and the last cell, relative | `<= 1e-3` | tolerances, closed form in the continuum | 1e-4 | 10 | solution verification |
| F2 | 1 | the same pipe with a wall at 500 K and gas at 300 K: `(Tw - T0)` falls as `exp(-4 St x/D)` between the same cells, relative | `<= 1e-3` | tolerances, as F1 | 1e-4 | 10 | solution verification |
| T1 | 1 | fresh gas at 300 K drives burnt gas at 1200 K along half the pipe, 200 cells: L1 of the burnt fraction over the pipe | `<= 0.0195` | half of the exact smearing of first-order upwinding, `sqrt(2 x dx/pi)/L = 0.040` for small Courant numbers | 0.009 | 2.2 | solution verification |
| T2 | 1 | T1 at every step: the burnt fraction stays in 0 to 1; pressure and velocity stay uniform, relative | `1e-12` beyond; `<= 1e-9` | tolerances, only rounding; closed form exact for the discrete problem | 1e-15; 1e-12 | 1000 | code verification |
| B1 | 1 | same input, two runs: bits of all cells | equal | the acceptance | equal | exact | code verification |
| B2 | 1 | nothing of today changes: `baseline_hashes` unedited | pass | rule 3 | no line of an existing solver changes | exact | unchanged default output |
| V1 | 1 | time of one step of a pipe of 1 500 cells, one thread | reported | - | 2.4e-4 s | none (reported) | code verification |
| J1 | 2 | small pulse at a junction of three equal pipes: reflected and transmitted, against -1/3 and 2/3 | `<= 5e-3` absolute | Rienstra and Hirschberg, Eqs. (4.55), (4.56); tolerances, published value | 1e-3 | 5 | code verification |
| J2 | 2 | closed network with junctions, plenum and throttle: mass, energy, species per step | `<= 1e-12` relative | the acceptance | 1e-14 | 100 | code verification |
| J3 | 2 | throttle between two pipes, steady, choked and not: against NASA's equation | `<= 1e-6` relative | as N1 | 1e-10 | 1e4 | code verification |
| V2 | 2 | pipes of a three-cylinder intake and exhaust, 1 500 cells of 4 mm, 720 degrees at 3000 rpm (0.04 s, about 10 000 steps), one thread, hosted ubuntu-24.04 | `<= 5 s` | the acceptance, "a few seconds" | 2.6 s | 2 | unchanged default output |
| K1 | 3 | a case file and the library give the same pressures | equal bits | the acceptance | equal | exact | code verification |

**Mutation,** committed with part 1: the outward flow takes the static in place of the total pressure of state 1. N2 must fail. Parts 2 and 3 each bring one of their own. No scratch-copy mutations are run, since nothing runs on this machine.

**Decision rule.** Part 1 stands if every row of part 1 holds and the mutation is caught. F-1512 is done when all rows hold, partial before.

## Not covered

No measured engine or pipe: all rows are verification, none is validation. Losses at bends and at junctions with mean flow; radiation loss at an open end; gas whose properties change with temperature or composition; fuel droplets; chemistry in the pipes; `f` as a function of the Reynolds number.

## Open questions for the maintainer

1. gamma of burnt gas is about 1.3 at exhaust temperatures and 1.4 in fresh air. One value makes the exhaust waves about 3 to 4 % too fast (the speed goes with the square root). (a) Keep one gas per network through part 2, then add gas properties by temperature and composition from `rcfd-reactor` as an item of its own, with a scheme that keeps the pressure at a contact; (b) do it before the network. Recommended: (a), since the ends and the balances do not depend on it. It has to be done before exhaust tuning is trusted.

## Addendum 1 (2026-12-27): part 1 as built, before its first run

Nothing has been run. `cargo clippy` with warnings as errors and `cargo fmt` pass for the new files; the tests run for the first time in the checks of the pull request, and their results go in the next addendum.

- **Interface for a cylinder:** `end_flow(gas, inside, area, end) -> EndFlow` in `crates/rcfd-fv/src/pipe1d.rs`, with `End::Opening { area, outside: Volume { p, t, y } }`. `Pipe::step(dt, ends)` returns the `EndFlow` of both ends, averaged over the step: mass, total enthalpy and species, positive into the pipe. A cylinder that subtracts `dt` times these balances to rounding. Its pressure is held during a step, which is of first order in time; the network of part 2 advances its volumes in both stages.
- **Added to the table:** two tests without a row, `the_end_reaches_its_limits` and `bad_input_is_refused`.
- **Deviation:** in D5 the balance of the two mass flows is solved in squares and in the velocity, not in the pressure, because the pressure follows from the velocity in closed form and the squares are smooth at rest. The equations are those of D5. An outflow without restriction needs no iteration.
- **A supersonic outflow** that no wave can enter leaves the pipe unchanged, also through a restriction it passes; D5 did not say this.

## Amendment 1 (2026-12-27, before the code it describes and before any run): an end whose flow the caller gives

The engine plan (ADR 1628, not on main yet) asks that a pipe end takes a flow of mass, enthalpy and composition from the caller at every step, so that the valve of a cylinder can be worked out outside this module. Two additions to part 1; no row or limit above changes.

**D10, a given flow.** `End::Flow { mass, enthalpy, species }`, in kg/s and W, positive into the pipe. The pipe gains exactly these. What the pipe adds is the force on its end: the wave relation of D5 with `rho1 u1 A` equal to the given mass flow. An inflow has the total temperature `H/(m cp)`; where it needs more than the speed of sound the end is sonic and the density follows from the mass, as in D5. An outflow larger than the sonic one cannot leave the pipe and is refused by name. The enthalpy is counted as `cp T` of the pipe's gas from 0 K; a cylinder with other gas properties has to convert.

**D11, a flow at every stage.** `Pipe::step_with(dt, ends)` asks the caller for the two ends at each of the two stages and shows it the gas at both ends of the pipe. `Pipe::step` is the same with ends that do not change.

| Id | Part | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| G1 | 1 | the case of C2 for 1000 steps with the flows of `end_flow` worked out by the caller at each stage and given as `End::Flow`, against the case itself: pressure, temperature, velocity over the speed of sound, burnt fraction of every cell | `<= 1e-8` relative | tolerances, the same discrete problem by two routes | 1e-12 | 1e4 | code verification |
| G2 | 1 | a flow into the start that follows a half sine and a steady flow out of the end: change of mass, energy and species in each step minus the given flows, over the total | `<= 1e-12` | the acceptance | 1e-15 | 1000 | code verification |
| G3 | 1 | an outflow of twice the sonic one is refused and the pipe keeps its state; flows without sense (heat without mass, more species than mass) are refused | exact | D10 | as stated | exact | code verification |

**Speed.** The plan assumes 0.1 microseconds per cell and stage. V1 reports the number in this unit as well.

**The place of the request (2026-12-27, added before any result was read):** the engine plan (ADR 1628, section 2, "Estimate", for the speed, and section 6, row 2 and the last paragraph, for the given flow), read on the branch `engine-programme-plan`.

## Amendment 2 (2026-12-27, before any code of part 2 and before any result of part 1 or 2 was read)

**Order.** The lead has answered the open question with (a): the network first, then gas properties by composition and temperature as the item F-1536, registered under the number 1641. Until then every text or result that shows exhaust waves says that they run about 3 to 4 % too fast.

**D7 made exact.** Module `crates/rcfd-fv/src/pipe_network.rs`. All pipes and plenums go through the two stages together.

- *Junction.* The unknown is the one static pressure `p`. A pipe whose closed-end pressure is above `p` gives gas: the outflow of D5 without a restriction, sonic at most. The others take gas at the pressure `p` with the mean total enthalpy and composition of the gas given, sonic at most. The mass balance changes sign between the lowest and the highest closed-end pressure. **Changed from D7:** the pipes that take gas share what was given in proportion to their mass flows, instead of one of them getting the remainder; the sum is then exact to rounding for mass, enthalpy and every species, and no flow can get the wrong sign.
- *Throttle between two pipes.* The unknown is the velocity of the gas leaving the pipe with the higher closed-end pressure. Its mass flow, given to the other pipe (D10), sets the pressure behind the opening; the flow through the opening between the total state before it and that pressure must be the same. Both pipes get the same numbers with opposite sign.
- *An end for a cylinder.* A node of the network whose end the caller gives at each stage, as in D11.

**D12, recovery factor.** `Pipe::set_recovery(r)`: the wall drives heat with `T + r u^2/(2 cp)`. The default is 1, as registered in D3, and gives the same bits as before.

**V2 is measured where the checks run.** The pull request's tests run on hosted Windows, not on ubuntu-24.04 as the row says. The limit stays and holds on either. A timing takes the best of at most three tries, since other tests share the runner; it applies to optimised builds.

| Id | Part | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| J1b | 2 | J1 with two equal pipes, which a wave must not notice: reflected and transmitted against 0 and 1 | `<= 5e-3` absolute | as J1 | 1e-3 | 5 | code verification |
| P1 | 2 | plenum of 2 litres on a pipe with an open end, first mode of amplitude 1e-3: frequency against linear acoustics, `x tan x = A L/V`, `x = 2 pi f L/c` | `<= 1 %` | the acceptance, resonance; the relation follows from `(V/(rho c^2)) dp/dt` = volume flow into the plenum | 0.1 % | 10 | code verification |
| J5 | 2 | the network of J2 at rest, 1000 steps: largest velocity over the speed of sound | `<= 1e-12` | tolerances, only rounding | 1e-14 | 100 | code verification |
| J6 | 2 | the network of J2 twice: bits | equal | the acceptance | equal | exact | code verification |
| H1 | 2 | recovery factor 0.9: a wall at `T + 0.9 u^2/(2 cp)` gives no heat to a uniform flow in one step, energy against the pipe without a wall; with the factor 1 the same wall cools it | `<= 1e-12` relative; energy lower | D12; tolerances, only rounding | 1e-16 | 1e4 | code verification |
| V3 | 2 | the three-cylinder pipes in 20 mm cells (300 cells), one cycle at 1000 rpm, one thread | `<= 2.2 s` | ADR 1628, section 6, row 12: 144 points in 10 minutes on 16 threads, with 30 cycles each: `600 x 16/(144 x 30)` s | 0.7 s | 3 | unchanged default output |

V3 takes the slowest speed of the map for all points and leaves nothing for the cylinders, whose time is not known here; the measured number says what is left for them.

**Mutation of part 2,** committed: a plenum loses internal energy in place of enthalpy. J2 must fail.

**The numbers** of the tests of part 2 are also written to the folder that the check uploads (`pr-out` or `gate-out`), if it exists.

## Addendum 2 (2026-12-27): part 2 as built, before its first run

Nothing of part 2 has been run; `cargo clippy` with warnings as errors and `cargo fmt` pass. The tests are in `crates/rcfd-fv/tests/pipe_network_f1512.rs` and run first in the checks of the pull request.

- **For a cylinder:** a `Node::Caller` is one end of a pipe. `Network::step_with(dt, ends)` shows the caller the gas and the section at all such ends at each of the two stages and takes an `End` for each; it returns the `EndFlow` of every pipe end, averaged over the step. `Network::max_dt(cfl, hottest)` needs the highest temperature behind these ends.
- **Steps in pipe1d.rs:** the step of one pipe is cut into the pieces a network calls. The arithmetic is meant to be the same; that is not checked by a comparison of bits with part 1.
- **H1** compares the ten cells in the middle of the pipe, which no wave from an end has reached in the step, and adds the control that the factor 1 changes the energy by more than 1e-9.
- **Added without a row:** `ends_can_be_changed_and_wrong_networks_are_refused`.
- **Not covered:** a junction has no loss, whatever the angles and the mean flow; a plenum has no heat loss; the cylinders of V2 and V3 are volumes of prescribed pressure, so the times are those of the pipes and nodes alone.

## Addendum 3 (2026-12-27): no case form of its own

Decided by the lead: part 3 is not built as registered in D8. The case form and the command come with the engine case (ADR 1628, section 6), so that pipes and cylinders have one form. Row K1 goes with them, and F-1512 stays partial until then. No result of any row has been read yet.
