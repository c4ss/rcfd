# ADR 1859: F-1803 registration: transport without the mass error of the flow

- Status: registered 2027-01-01, before any code of F-1803
- Item: F-1803
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`
- Branch `f1803-transport-without-mass-error`, on top of `f1796-heat-in-sst-runs` (682e96244), whose `SweepExtras::advective` it uses

Size (agent): small, one pull request

Brief: [docs/adr/briefs/f1803-transport-without-mass-error.md](briefs/f1803-transport-without-mass-error.md)

## What is wrong

Temperature, scalars and species share one sweep, `div(phi s) - div(D grad s) = S`. In a cell whose fluxes do not add up to zero, `s div(phi)` is a source. So a scalar that is 1 everywhere does not stay 1 in a flow that has not settled, and a scalar with 1 at the inlet can stand above 1. A user's run that hovered showed values of that kind. That this is the cause there is likely, not proven.

## Design

- **D1.** A key `solver.transport_mass_error`: `kept` (default, every bit as before) or `removed`. With `removed` the sweep solves `div(phi s) - s div(phi) - div(D grad s) = S`, implicitly. With the upwind part the diagonal is then the sum of the inflows, so a sweep with `upwind` makes no new extreme.
- **D2.** It acts on the temperature, the scalars and the species of runs of constant density: `simple`, `simplec`, `coupled`, `piso`, `pimple`. The turbulent temperature of F-1796 has this form always; the key changes nothing there.
- **D3.** In time too: with constant density on a mesh at rest the fluxes of a cell add up to zero in the exact solution, whatever the time step. On a moving mesh they do not, but those runs refuse temperature and scalars already.
- **D4.** Periodic faces: the sum of the outflows takes the flux of the face itself, which is known, so `solver.periodic_scheme = "internal"` needs nothing more.
- **D5.** The price: the balance over the domain closes to the mass error only. Monitors give what is missing: `mass_error_heat` (W), and `mass_error_<name>` for every scalar and species that the flow carries, counted from the mean value.
- **D6.** Refused, with the key named: variable density, VOF, the compressible solver, `phase_change`, and a case without temperature, scalars and species.
- **D7.** The default stays `kept`. Whether it should change is a question for the maintainer once cases have been run with it.

## Checks

A channel, 40 by 10 cells, laminar, Reynolds number 100 on its height, uniform inlet; where not stated, stopped early or with a loose pressure solve so that it is not settled.

| Row | Check | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| A1 | key left out against `kept`: case hash, written case, all fields | equal bits | default unchanged | equal | exact | unchanged default output |
| M1 | `simplec` stopped after 6 iterations: temperature, a scalar and a species, uniform at the start and at the inlet, no flux through walls: largest relative departure with `removed` | 1e-10 | a uniform field solves the equation exactly; linear tolerance | 1e-13 | 1000 | code verification |
| M2 | the same with `kept` | above 1e-6 | the fault has to be there for M1 to mean anything | 1e-2 | not stated | code verification (control) |
| M3 | M1 and M2 with `pimple`, pressure solves to 1e-2 only, 5 steps | 1e-8; above 1e-6 | linear tolerance in time is 1e-10 per step | 1e-10 | 100 | code verification |
| M4 | M3 on a channel periodic along the flow with `periodic_scheme = "internal"`, started from an uneven velocity | as M3 | as M3 | 1e-10 | 100 | code verification |
| B1 | inlet 1, start 0, `upwind`, every one of the first 40 iterations of `simplec`: lowest and highest value with `removed`; with `kept` reported | beyond 0 and 1 by 1e-10 at most | D1: no new extreme | 1e-13 | 1000 | code verification |
| S1 | settled flow, two streams of different scalar and temperature, `linear_upwind`: `removed` against `kept`, over the range | 1e-8 | both solve the same equation once the fluxes add up; two orders above the tolerance of the run | 1e-10 | 100 | code verification |
| S2 | S1: outflow through all sides plus the monitor of D5, over the flow through the inlet | 1e-9 | tolerances.md, one sum by two routes | 1e-11 | 100 | code verification |
| R1 | every refusal of D6 | an error at the key | D6 | | not stated | code verification (behaviour) |
| U1 | all tests and `baseline_hashes` that exist | unedited, green | | green | not stated | unchanged default output |

**Planted fault.** The sum is taken over the inner faces only, so cells at the sides keep theirs: M1 must fail.

**Decision rule.** Done when every row holds. A miss of A1, S1 or U1: nothing is merged. Another miss: partial. No limit changes after a run.

**Not covered:** whether it cures a given run that hovers; the turbulence equations, which have sweeps of their own.

## Sources

The form follows from the product rule, `div(phi s) = phi . grad s + s div(phi)`, summed over a cell.

## Amendment 1, 2027-01-01: how large the fault is in time, before the first judged run

The cases were run by hand with the program without the key, so in the form `kept`, to see whether the control rows have a fault to show. All start and enter at 300 K and have no heat through their walls.

| Case | Lowest and highest temperature | Continuity residual at the end |
|---|---|---|
| M2, `simplec`, 6 iterations | 299.94 and 300.07 K | 1e-4 |
| M3, `pimple`, 5 steps | 299.998 and 300.002 K | 3e-6 |
| M4, periodic box, `pimple`, 5 steps, start velocity that does not conserve mass | 269.4 and 333.7 K | 3e-6 |

So runs in time have the fault as well, and it is largest where the start does not conserve mass: the temperature then keeps an error of a tenth of its value although the residual at the end looks small. M4 is the row in time that matters most. It gets no new limit; its `kept` side must in addition be above 1e-2, so that the row keeps showing a fault of this size.
