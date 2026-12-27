# ADR 1642: F-1537 registration: burnt gas in chemical equilibrium

Status: **REGISTERED 2026-12-27, written before any code of F-1537 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/burnt-equilibrium.md` ([the brief](briefs/burnt-equilibrium.md)). Rules: `docs/process/agent-rules.md`, version 10. It builds on [ADR 1630](1630-f1525-registration-one-closed-engine-cylinder.md) (the closed cylinder) and on the equilibrium solver of F-112, [ADR 0013](0013-reactor-and-fwh.md).

Size (agent): done; 0; 0; 0; 100000

## What it is for

Above about 2000 K part of the CO2 and H2O falls apart and takes up heat. A frozen burnt gas is therefore too hot and its pressure too high, which flatters the calculated torque. This item gives the burnt zone of the closed cylinder the properties of a gas in chemical equilibrium, as an option. The frozen gas stays the default and keeps its bits.

## Sources that were read

| Source | Place | Used for |
|---|---|---|
| B. J. McBride, M. J. Zehe and S. Gordon, NASA/TP-2002-211556, ntrs.nasa.gov/citations/20020085330 | Eqs. (1) to (3) and the standard state of 1 bar, p. 2; coefficients of Ar p. 55, CO p. 84, CO2 p. 85, H p. 126, H2 p. 130, H2O p. 131, N p. 152, NO p. 155, N2 p. 156, O p. 164, OH p. 165, O2 p. 166 | heat capacity, enthalpy and entropy of the 12 species |
| B. J. McBride and S. Gordon, NASA Reference Publication 1311, part II (1996), ntrs.nasa.gov/citations/19960044559 | Example 3, pp. 68, 121 to 124; air as `N 1.56170 O .41959 AR .00937 C .00032`, 28.9651785 g/mol | published equilibrium values |

The page numbers are the printed ones. The coefficients were taken from the text of the PDF by a script; for each species the enthalpy at 298.15 K comes back as the printed heat of formation to all its digits, and both ranges meet at 1000 K within 5e-8.

## Design

**D1, the gas.** Moles of C, H, O, N and Ar, in any amount, with at least as much O as C (no soot). Species: Ar, CO, CO2, H, H2, H2O, N, N2, NO, O, O2, OH. `rcfd_reactor::equil::equilibrium_tp` gives the composition at given temperature and pressure; it is used, not copied or changed. That solver's standard state is 1 atm and the coefficients hold for 1 bar, so `ln 1.01325` is taken off the entropy constant.

**D2, the zero of enthalpy.** ADR 1630 counts enthalpy from 298.15 K and adds the heat `q` of the charge. Here the enthalpy of the burnt gas is counted from its atoms as CO2, H2O (gas), N2, O2 and Ar at 298.15 K. So `q` stays the lower heating value of the fuel in the charge, for a rich mixture too, and what dissociation or missing oxygen holds back shows as enthalpy of the burnt gas.

**D3, table.** One solution costs far too much for every stage of every step. Before the run, `h` and the gas constant `R` are tabulated over T (600 to 3600 K in steps of 50) and `ln p` (0.2 to 400 bar in 30 steps). In between they are cubic in both, with slopes from differences of order 4, so that value and first derivatives have no jump. The cycle uses the exact derivatives of this interpolant: then the first law holds for the table itself, and the error of the table stays apart from the error of the time integration. A burnt zone outside the table is an error, not an extrapolation.

**D4, cylinder.** With `h(T, p)` and `R(T, p)`, `cp = h_T`, `k = (R + T R_T)/cp`, the equation of ADR 1630, D4, for `dp` keeps its form with `kb = k` and one more term in its denominator:

`mb (k h_p - T R_p)`.

It is zero for the frozen gas. T and p follow from the state by Newton's method for the two equations `h(Tb, p) = Hb/mb` and `p V = mu Ru Tu + mb R(Tb, p) Tb`. For a charge that burns at once, the energy `h - R T` is given instead.

**D5, frozen counterpart.** The same table can be filled with the products of complete combustion, frozen. The difference between both runs is then dissociation alone.

**D6, what it is not.** Equilibrium at every angle. In an engine the composition freezes during the expansion, NO first, so the truth lies between both options. The unburnt zone stays frozen. Equilibrium stays inside the cylinder: before the exhaust valve opens, the burnt gas becomes a frozen gas at the same volume and energy, both counted from the zero of D2; what CO and H2 are left at that moment give up their heat there. The item that uses the option (F-1531) makes that change.

## Checks

File `crates/rcfd-engine/tests/burnt_equilibrium_f1537.rs`. "Tolerances" is [tolerances.md](../process/tolerances.md). Rows A1 to A3 use Example 3: 17 kg air per kg of fuel, the fuel 0.4 toluene and 0.6 n-octane by mass, at 100, 10 and 1 bar and the printed 2419.334, 2391.604 and 2340.157 K.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| A1 | mole fractions against the printed ones, relative: those of 1e-2 and more; those from 1e-4 to 1e-2; smaller ones | `<= 1e-2`; `<= 0.15`; reported | the acceptance; see "The limits of A" | 4.2e-3; 0.11 (OH); 5e-4 | 2; 1.3 | code verification |
| A2 | molar mass, `cp` of the reacting gas, and the isentropic exponent `-(dln p/dln v)_s`, relative | `<= 5e-4`, `<= 3e-2`, `<= 1e-2` | as A1 | 1.5e-4, 4.2e-3, 4.3e-4 | 3, 7, 23 | code verification |
| A3 | enthalpy from the elements against the printed 317.83 kJ/kg; temperature that belongs to 317.83 kJ/kg against the printed one | `<= 10 kJ/kg`, `<= 5 K` | as A1 | 2.9 kJ/kg, 1.3 K | 3, 3 | code verification |
| B1 | stoichiometric gas at 1500, 2200, 3000 K and 1, 50 bar: `ln` of the mass action of CO2 = CO + O2/2, H2O = H2 + O2/2, H2O = OH + H, N2 + O2 = 2 NO and O2 = 2 O against the Gibbs energies; amounts of the atoms, relative | `<= 1e-8`; `<= 1e-10` | tolerances, a condition the solver does not test itself | 1e-12 | 1e4; 100 | code verification |
| B2 | the table halfway between its nodes in T and in `ln p`, everywhere, against the solver: `R` relative, `h` over `1300 T` | `<= 1e-5` | tolerances, the same problem by two routes | 9.2e-7 | 11 | solution verification |
| B3 | the whole stoichiometric charge burnt at once at top dead centre: the solver at the temperature and pressure found gives `p V = m R T`, relative, and the energy of the charge plus its heat, over the heat | `<= 1e-5` | as B2 | 1e-6 | 10 | code verification |
| B4 | the case of ADR 1630, A3, with a table filled from its frozen polynomial gas, against the run without a table: pressure at every step, relative | `<= 1e-8` | tolerances, the same problem by two routes; the table is exact for that polynomial | 1e-11 | 1000 | code verification |
| B5 | that case with the stoichiometric gas in equilibrium, steps of 0.1 degrees: first law as in A3 there; work against steps of 0.05, relative | `<= 1e-6` each | the acceptance of F-1531; tolerances, solution verification | 1e-8 | 100 | code verification |
| B6 | B5 twice, the table built twice: bits | equal | the plan's rule, same input same bits | equal | exact | code verification |
| C1 | refused by name: more carbon than oxygen, a negative amount, a burnt zone outside the table, the frozen counterpart of a rich gas | each refused | D1, D3, D5 | as stated | exact | code verification |
| V1 | time of one closed cycle in steps of 0.5 degrees, frozen gas and table; time to build the table | reported | the acceptance (cost stated) | 0.3 ms, 1 ms, 50 ms | none (reported) | code verification |
| V2 | B5's work, efficiency, peak pressure and peak temperature against the frozen counterpart of D5 | reported | D5 | work lower by a few per cent | none (reported) | code verification |

Rows A1 to A3 compare with another program and its data, not with a measurement, so they are no validation.

**The limits of A** were set before the estimates were worked out, from the reasoning below, and were not changed by them. The 2002 data are newer than those of the 1996 program: for OH they name a heat of formation from 2002. At 2400 K a difference of 2 kJ/mol moves the share of OH by a tenth, which is why the small shares get 0.15. That the old value was higher by about 2 kJ/mol is my inference from the result, not read in a source.

**Arithmetic done for the estimates,** in a script outside the repository, which repeats the solver's iteration on the same coefficients. It gave the numbers in the column "Estimate" of A1 to A3 and B2, so for these rows the check is not a blind prediction. It also showed that the iteration converges at every node of the table for equivalence ratios 0.6, 0.85, 1 and 1.2, and fails at 300 and 400 K for the rich gas; the table stays above that. No code of this repository was run.

**Mutation,** committed: the term of D4 is left out. The first law of B5 must fail.

**Decision rule.** Done if A1 to A3, B1 to B6 and C1 hold and the mutation is caught; partial otherwise.

## Not covered

Rates of reaction: no formation of NO or CO, only their equilibrium, which is not an emission. Soot. Dissociation in the unburnt zone. A measured engine.

## Addendum 1 (2026-12-27): as built, before its first run

No check has run. `cargo clippy` with warnings as errors and `cargo fmt` pass for the crate.

- **Built as designed,** D1 to D5, in the module `dissociation`; `ClosedCycle::run_with` takes the table, `run` is as before. `ClosedCycle::burnt` is not used when a table is given.
- **The term of D4** stands in the code as an addition to the volume in the denominator, not as a term of its own. The two are the same; written this way the committed mutation patch of ADR 1630 still applies unchanged.
- **Added to the table:** a test without a row, `the_state_comes_back_from_enthalpy_and_from_energy`, for the Newton iteration of D4 beside another gas.
- **The change to a frozen gas before the exhaust valve opens** (D6) is not built here; F-1531 makes it.
- **The cases stay inside the table.** The script of the estimates puts the burnt zone of B4 and of the frozen gas of V2 between 1780 and 2480 K, at up to 68 bar.
- Reference values: `docs/reference-data.d/1642-F-1537.part` ([the file](../reference-data.d/1642-F-1537.part)).

### For the lead: roadmap entries

Status until the checks have run: partial.

> ADR 1642, 2026-12-27, partial: the burnt zone of the closed engine cylinder can be a gas in chemical equilibrium (rcfd_engine, ClosedCycle::run_with): 12 species with the NASA coefficients of 2002, solved by rcfd_reactor and tabulated over temperature and pressure before the run. The frozen gas stays the default. The limits, some of them against NASA RP-1311 Example 3, are registered; the checks have not run yet.

Gap:

> The registered checks have not run yet. Equilibrium at every angle and no rates of reaction, so it gives no NO or CO emission. The change to a frozen gas before the exhaust valve opens comes with F-1531. Nothing is compared with a measured engine.
