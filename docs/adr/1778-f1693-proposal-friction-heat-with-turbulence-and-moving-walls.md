# ADR 1778: F-1693 proposal: friction heat of a fast gas with turbulence and with moving walls

Status: **SCOPE ONLY, 2026-12-31.** No code, no run, nothing registered. Limits marked "proposed" become binding only in a registration of their own.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the lead's order. What it says about today's code was read in the code and not run.

## In short

- Gas that is slowed down at a wall warms up by friction. The variable-density solver can compute that with `energy.viscous_heating = true`, but it is **off by default**, and a run says nothing about it.
- With k-omega SST the key is untested, and with a wall function two parts are missing or wrong.
- It matters where the gas is fast: at the seat of a valve that is barely open the flow is near the speed of sound.

## How large the error is

With the key off, the energy equation carries the total enthalpy but leaves out the work of the friction forces. An adiabatic wall then takes about the temperature `T` of the passing gas instead of

    T_wall = T (1 + r (g-1)/2 M^2)

`g` is 1.4. For the factor `r` of turbulent air I take 0.9, the value commonly used; no source was opened for it, and the registration needs one.

| Mach number | Missing wall temperature, relative | At 300 K |
|---|---|---|
| 0.1 | 0.2 % | 0.5 K |
| 0.3 | 1.6 % | 5 K |
| 0.6 | 6.5 % | 19 K |
| 1.0 | 18 % | 54 K |

The wall heat is wrong by this temperature over the difference between wall and gas. If the two differ by 50 K, the error at Mach 0.3 is a tenth of the wall heat and at Mach 1 all of it.

**Not affected at resting adiabatic walls:** the total energy of the whole flow, because friction at a wall that stands still does no work. The mass flow changes only through the temperature near the walls. At a wall that moves along the gas, its work is missing.

## What the code does today

| Case | Key off (default) | Key on |
|---|---|---|
| laminar, both modes | friction heat missing | present; checked in a Couette flow over time (ADR 0009, T6), steady runs unchecked |
| k-omega SST, resolved wall layer | missing | laminar and eddy viscosity in the stress; **never checked** |
| k-omega SST, wall function, resting wall | missing | the stress of the wall cell comes from its coarse gradient, and the thermal wall law has no friction term |
| k-omega SST, wall function, moving wall | missing | also the work of the wall is wrong: it takes the stress of the cell, not the friction that the wall law gives |

## Which mode for a barely open valve today

**`fluid.mode = "compressible"`, with `energy.viscous_heating = true`.** `low_mach` is not usable for it: its density does not follow the local pressure, so it has neither a speed of sound nor a choked flow, and it takes no inlet with a total pressure.

What nobody has checked there: SST in this solver above Mach 0.2, a choked gap, and wall heat with a wall function at high speed. The wall heat at such a seat should not be used for a design yet.

## Work

1. **Wall function.** Stress in the wall cell and work of a moving wall from the friction of the wall law; a friction term in the thermal wall law, in the form of an open published source that is opened before the registration.
2. **Checks with turbulence**, below.
3. **A message.** A run whose Mach number rises above 0.3 with the key off says once how much wall temperature is missing. The default stays off, because existing results must keep their bits; whether it should change is a question to the maintainer.

## Checks for the registration

| Check | Proposed limit |
|---|---|
| Turbulent Couette flow between a resting and a moving wall, both modes, resolved layer and wall function: heat out through the two walls equals friction times wall speed | 1e-6 |
| Adiabatic plate, SST, Mach 0.3, 0.6, 0.9: the factor `r` against a published measured value | limit from the source |
| The same with a first cell at y+ 50 against the resolved run | 10 % of the temperature rise |
| Short orifice from below to above the choked pressure ratio, adiabatic walls: total enthalpy at outlet and inlet equal; mass flow no longer changes above it | 1e-6; 0.5 % |
| Wall that moves through gas against gas that passes a wall, compressible (row G2 of ADR 1774) | falls with the mesh at the order of the scheme |
| Runs with the key off | equal bits |
| Planted fault: stress of the cell in place of the wall friction | caught by the first check |

Acceptance, proposed: every row of a registration with these checks passes, and `docs/case-schema.md` no longer names the gap.

Depends on F-1503, and on F-1585 for the moving walls. Size: small to medium; the terms exist and two places in the wall treatment change.

## Not covered

Shocks at the seat, compressibility corrections of the turbulence model, `real_gas`, heating of the solid valve.

## Question to the lead

Before or after the measured valve (V5 of ADR 1774)? Recommended: after F-1585 and before V5, because a measured valve may well have been run near the choked state.
