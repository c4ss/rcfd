# ADR 1871: F-1815 registration: an inflow without a temperature says so

- Status: registered 2027-01-01, before any code of this item
- Item: F-1815
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`

Size (agent): one set-up rule, one test file; 0; 0; 0; 24767

Brief: [docs/adr/briefs/f1815-an-inflow-without-a-temperature.md](briefs/f1815-an-inflow-without-a-temperature.md)

## What the program does today

`boundaries.<patch>.temperature` is `zero_gradient` where the case does not give it. On an inflow the fluid then comes in with the temperature of the cell beside the patch, whatever that is. Nothing holds the temperature of the incoming fluid: it stays near `initial.temperature` by chance, and it drifts where a wall heats the first cells. Two runs of F-1797 (ADR 1853, amendment 5) had such an inflow on steep cells by mistake. One reached 1e7 K with the guard off, the other went from -812 to 1464 K in time.

No rule of `validate`, of the start or of the run names it. A `temperature_value` beside the default kind is not named either.

A temperature below 0 K in a run is seen only by the watch of values of ADR 1733 (`solver.value_range_guard`), which looks at runs of variable density, free surfaces and the compressible solver. A run with constant density goes on below 0 K. That is reported to the lead and is not part of this item.

## Design

- **D1.** Warning SV333, category `boundary`, path `boundaries.<patch>.temperature`, one for each such patch. It stands with SV315 to SV317 (ADR 1597), from the start state, before the first iteration. No fix is offered: the temperature is the user's.
- **D2.** It is given when the energy equation is solved, the temperature condition in use on the patch is the zero gradient, and the patch lets fluid in for certain:
  - its velocity is prescribed and the net flow through its faces goes in, by more than 1 % of its area times its speed (the share of SV315; a wall that slides or turns has none), or
  - it is a `freestream` patch with prescribed inflow faces, or
  - its `bc_kind` is `total_pressure_inlet`.
- **D3.** Steady and transient runs with constant density, and runs of variable density. There the inlets of `vd_inlet` set their own temperature and stay silent by the condition in use.
- **D4.** Silent: outlets and pressure patches, also where fluid may flow back; openings; periodic sides; `heat_flux` and `convection` on an inflow, which somebody has chosen; a `mass_flow` patch with a `mass_flow_source_patch`, whose fluid has no temperature that the user could write.
- **D5.** Nothing of a run changes.

## Checks

| Row | Check | Limit | Source of the limit | Margin | Kind |
|---|---|---|---|---|---|
| W1 | channel with the energy equation, inlet with a velocity and no temperature: steady, in time, and as a gas of variable density | one SV333, at the inlet | D2, D3 | exact | code verification (behaviour) |
| W2 | the same with `mass_flow`, `total_pressure_inlet` and a `freestream` patch | one SV333, at that patch | D2 | exact | code verification (behaviour) |
| W3 | the channel with the inlet's temperature given; with a `heat_flux` there; without the energy equation; with the flow turned round, so that the patch is an outlet by velocity | no SV333 | D4 | exact | code verification (behaviour) |
| W4 | a cavity with a sliding lid, and a periodic channel, adiabatic there | no SV333 | D4 | exact | code verification (behaviour) |
| W5 | why it matters: the channel with walls of 350 K and a start of 300 K, inlet without a temperature against one of 300 K: temperature of the fluid that comes in at the end | differs by more than 5 K | judgement; shows that the warning is about something | unknown | code verification (control) |
| W6 | all tests that exist, among them the shipped cases that must give no SV315 to SV317 and the right halves of the pairs of F-1460 | unedited, green | D5 | not stated | unchanged default output |

**Planted faults.** The direction of the flow is turned round in the rule (W1 and W3 must fail). The sliding lid counts as an inflow, by the size of the speed and not its part across the face (W4 must fail).

**Decision rule.** Done when W1 to W6 hold. A red test of W6 is named to the lead and not edited.

**Not covered.** An inlet given by pressure alone (`velocity = "zero_gradient"`, `pressure = "fixed"`), whose direction is known only in the run; a velocity that is zero at the start and grows in time; species and scalars without a value at an inflow.
