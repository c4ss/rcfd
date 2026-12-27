# ADR 1630: F-1525 registration: one closed engine cylinder with two gas zones

Status: **REGISTERED 2026-12-27, written before any code of F-1525 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/engine-cycle.md` ([the brief](briefs/engine-cycle.md)). Rules: `docs/process/agent-rules.md`, version 10. The plan is ADR 1628, which is not on main yet.

Size (agent): done; 0; 0; 1; 78000

## What it is for

The torque of an engine is the work of its gas on the piston. This item calculates that work for one cylinder from the moment both valves are closed until one opens. The valves (F-1530) and the first torque curve (F-1531) build on it.

## Sources that were read

| Source | Place | Used for |
|---|---|---|
| F. J. Zeleznik and B. J. McBride, "Modeling the Internal Combustion Engine", NASA Reference Publication 1094 (1985), ntrs.nasa.gov/citations/19850011423. Printed page numbers; the file has 8 more | Eqs. (I-85) to (I-88), pp. 25, 26 | volume and wall area over the crank angle |
| the same | Eqs. (I-75), (I-77), p. 23 | two zones with one pressure; each touches the share of the wall that equals its share of the mass |
| the same | Eqs. (I-99) to (I-102), pp. 29, 30 | the Wiebe burn function |
| the same | Eqs. (I-105), (I-108), pp. 31, 32; input table, p. 159 | heat transfer coefficient; Eichelberg's form and its constant |
| the repository | `crates/rcfd-reactor/src/mech.rs` | the form of the heat capacity polynomials |

The balances and closed forms below are derived from first principles. No engine program and no documentation of one was used.

## Design

**D1, the crate.** `crates/rcfd-engine`, library only, no dependency. It gets layer 4 of `workspace_graph.rs`, above `rcfd-reactor` (1) and `rcfd-fv` (3), whose pipes a later item attaches, and below `rcfd-api` (5). SI units; crank angle in radians, 0 at the top dead centre of combustion.

**D2, volume.** `V = Vc + (pi B^2/4) s`, `s = a (1 - cos t) + l - sqrt(l^2 - a^2 sin^2 t)`, `a` half the stroke, `l` the rod, `Vc` the swept volume over `r - 1`. The wall area is that of the crown and head, given or two flat discs, plus `pi B s`.

**D3, gases.** A gas has a constant R and a heat capacity that is a polynomial of degree 4 in two temperature ranges. Its enthalpy `h` is zero at 298.15 K and has no step where the ranges meet. Two gases mix by mass. The composition of a zone is frozen: **dissociation of the burnt gas is left out**, which makes it too hot at high load.

**D4, state.** Masses `mu`, `mb` of the unburnt and the burnt zone and their enthalpies `Hu = mu hu`, `Hb = mb hb`. The temperatures follow from `h`, the pressure from `p V = mu Ru Tu + mb Rb Tb`. With `dm` the burning rate, `q` the heat set free per kg burnt (at constant pressure and 298.15 K) and `Q` the heat to the wall:

`dHu = Vu dp - hu dm - Qu`, `dHb = Vb dp + (hu + q) dm - Qb`.

Differentiating the volume constraint, with `k = R/cp`:

`(V - ku Vu - kb Vb) dp = -p dV - ku Qu + kb ((hu + q - hb) dm - Qb) + (Rb Tb - Ru Tu) dm`.

The energy `Hu + Hb - p V` is nowhere set equal to heat minus work. So the first law is a check of the calculation, not true by construction. While `mb` is zero, `Tb` is the temperature at which burnt gas has the enthalpy `hu + q`, the limit for a small zone.

**D5, burning.** `x = 1 - exp(-a z^n)`, `z` the share of the burn duration that has passed, ended at `z = 1` where the share burnt is `f = 1 - exp(-a)`. `f` is the input, at most 0.9999; the rest stays unburnt. It is integrated as `dm = mu a n z^(n-1) / duration`, which cannot make `mu` negative. The NASA report lets the rest burn on; this item does not. Alternatively the whole charge burns at one angle, at constant volume.

**D6, wall heat.** `Qi = h(p, Ti) A (mi/m) (Ti - Tw)` for each zone, `h = c1 + c4 v^(1/3) (p T)^(1/2)`, `v` the mean piston speed: two of the four terms of Eq. (I-105). The report's program sets `c4 = 1.250427e-5` for Eichelberg's form (p. 159). Its table gives no unit; it works in cal, cm, s, atm and K, so I read cal/(cm2 s K) with v in cm/s and p in atm. In SI that is `1.250427e-5 * 41840 * 100^(1/3) / 101325^(1/2) = 7.629e-3`. It is an input with this default. One wall temperature.

**D7, integration.** The classical Runge-Kutta scheme of order 4 in equal steps, with the start and the end of burning on step ends, so that every section is smooth for an integer `n`. The first step of burning starts with `mb = 0`.

## Checks

File `crates/rcfd-engine/tests/closed_cycle_f1525.rs`. Bore 75 mm, stroke 90 mm, rod 144 mm, compression 12 unless said. "Tolerances" is [tolerances.md](../process/tolerances.md).

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| A1 | no heat, constant properties, from -180 to 180 degrees in steps of 0.5: largest relative change of `p V^gamma` | `<= 1e-6` | the acceptance | 1e-8 | 100 | code verification |
| A2 | the whole charge burnt at top dead centre, constant properties, steps of 0.5, compression 8 and 12, gamma 1.3 and 1.4: efficiency against `1 - r^(1-gamma)`, absolute | `<= 1e-6` | the acceptance | 1e-8 | 100 | code verification |
| A3 | burning from -20 to 30 degrees (`n` 3, `f` 0.999), wall heat, two gases of different R with heat capacities that vary with temperature, steps of 0.1: change of the energy of both zones, worked out from their masses and temperatures, plus work plus wall heat minus heat set free, over the heat set free, at every step | `<= 1e-8` | the acceptance | 1e-10 | 100 | code verification |
| A4 | the case of A3 in steps of 1, 0.5 and 0.25: observed order of the work, of the wall heat and of the error of A3 | at least 3.5 each | tolerances, order of accuracy (within 0.5 of 4) | 4 | none | solution verification |
| A5 | the case of A3 twice: bits of every point | equal | the acceptance | equal | exact | code verification |
| B1 | the burning of A3 without wall heat, one gas of constant properties, steps of 0.1: `p V^gamma` at the end against `p1 V1^gamma + (gamma-1) q m` times the integral of `V^(gamma-1) dx`, worked out in the test by Simpson's rule | `<= 1e-8` relative | tolerances, the same problem by two routes | 1e-10 | 100 | code verification |
| B2 | in B1 at every step: burnt share against D5's closed form, absolute; temperature of the unburnt zone against `T1 (p/p1)^((gamma-1)/gamma)`, relative | `<= 1e-8` | as B1 | 1e-10 | 100 | code verification |
| B3 | gas in a volume that hardly changes (stroke 1 nm), constant coefficient: `T - Tw` against `exp(-h A t/(m cv))` | `<= 1e-6` relative | tolerances, closed form | 1e-8 | 100 | code verification |
| B4 | coefficient of D6 at 8 m/s, 20 bar, 1000 K against the hand value from the NASA constant | `<= 1e-4` relative | the constant converted in D6 to four digits | 5e-5 | 2 | code verification |
| C1 | input without sense is refused by name: compression 1, rod shorter than the crank, `f` of 1, burning outside the closed part, a step of 0 | each refused | D2, D5 | as stated | exact | code verification |
| V1 | time of one closed cycle in steps of 0.1 | reported | - | 2 ms | none (reported) | code verification |

**Mutation,** committed: the wall heat of the burnt zone is left out of the equation for `dp`. A3 must fail. No scratch-copy mutations, since nothing runs on this machine.

**Decision rule.** Done if A1 to A5, B1 to B4 and C1 hold and the mutation is caught; partial otherwise.

## Not covered

No measured engine: all rows are verification, none is validation. Dissociation; more than one wall temperature; blow-by and crevices; the terms of Eq. (I-105) with the Reynolds number and radiation; knock and friction (F-1531); valves (F-1530).

## An existing test that has to change

`layering_matches_architecture_doc` in `crates/rcfd-cli/tests/workspace_graph.rs` stops with "unknown crate" at any crate it does not list. One line has to be added for `rcfd-engine`. It is not made here; the exact patch is given to the lead.

## Open questions for the maintainer

1. May the line `"rcfd-engine" => 4` be added to `workspace_graph.rs`? (a) yes; (b) no crate of its own, the engine becomes a module of `rcfd-reactor`, which then could not use the pipes of `rcfd-fv`. Recommended: (a). Without (a) the pull request cannot pass.

## Addendum 1 (2026-12-27): as built, before its first run

No check has run. `cargo clippy` with warnings as errors and `cargo fmt` pass for the crate. The checks run for the first time in the pull request, and their numbers go in the next addendum.

- **Built as designed,** D1 to D7, in the modules `geometry`, `gas`, `burn`, `wall` and `cycle`. An empty zone has no temperature in the result.
- **Added to the table:** a test without a row, `the_gas_has_no_step_and_mixes_by_mass`, for the parts of D3 that the cycles do not reach.
- **The unit of the NASA constant** (D6) is my reading, not a statement of the report. B4 checks the conversion, not the reading.
- **The one line in `workspace_graph.rs`** was approved by the maintainer on 2026-12-27 ("yes to all three, make those changes") and is on this branch as the patch given to the lead, in a commit of its own. This answers question 1 with (a).

### For the lead: roadmap entries

Status until the checks have run: partial.

> ADR 1630, 2026-12-27, partial: one closed engine cylinder as a library (rcfd_engine): slider-crank volume, an unburnt and a burnt gas zone with one pressure, Wiebe burning or the whole charge at once, wall heat by Eichelberg's form from NASA RP-1094. The limits are registered; the checks have not run yet.

Gap:

> The registered checks have not run yet. All of them are verification: nothing is compared with a measured engine. Dissociation of the burnt gas is left out.
