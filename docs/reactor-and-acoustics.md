# Reactor cases (`rcfd reactor`, F-112) and FW-H acoustics (`rcfd acoustics`, F-136)

`rcfd reactor` runs a zero-dimensional chemical reactor, and `rcfd acoustics` runs a far-field acoustic calculation from a
permeable data surface. Both are stand-alone commands that read their own JSON input rather than a CFD case. For users who
want to run either command, this page gives what each computes, its limits, and the input file with every key.

The reactor work is partial (it has no flame-speed solver). The acoustic command works from a permeable surface in a medium
at rest and leaves out the volume quadrupole. For moving blade surfaces, uniform flow, rotor tones and noise metrics read
[acoustics.md](acoustics.md) instead.

Both commands print a summary or CSV and report every problem with its JSON path. They exit with code 3 for an invalid
input, 1 for I/O failures and 2 for usage. Checks, limits and results are in `docs/adr/0013-reactor-and-fwh.md`.

## `rcfd reactor <case.json> [--out <file.csv>]`

Limits: ideal gas only, constant-area constant-pressure plug flow without pressure drop, no heat exchange model, no
surface chemistry, no sensitivity analysis.

### Reactor case file

```json
{
  "mechanism": {"chemkin": "grimech30.dat", "thermo": "thermo30.dat"},
  "reactor": {
    "type": "constant_volume",
    "energy": "adiabatic",
    "temperature": 1100, "pressure": 101325,
    "composition": {"mole": {"H2": 2, "O2": 1, "N2": 3.76}},
    "end_time": 0.01
  },
  "tolerances": {"rtol": 1e-8, "atol_t": 1e-8, "atol_y": 1e-14}
}
```

* `mechanism.chemkin` (required) and `mechanism.thermo` (optional if the mechanism file has an inline THERMO section):
  paths relative to the case file. The CHEMKIN-II text format is read: ELEMENTS (optional `NAME/weight/`), SPECIES,
  THERMO (NASA-7, fixed columns), REACTIONS with `CAL/MOLE` (default), `KCAL/MOLE`, `JOULES/MOLE`, `KJOULES/MOLE`,
  `KELVINS`, `EVOLTS`; third bodies and efficiencies, `(+M)`/`(+X)` falloff with `LOW` and `TROE`, `REV`, `DUPLICATE`.
  `FORD /species order/` sets a forward order of an elementary irreversible reaction, and A's unit then follows the sum
  of the orders (ADR 1202). `PLOG /p A b E/` tabulates the rate of a reaction without a third body over pressure (p in atm, ADR 1767):
  the logarithm of the rate is linear in the logarithm of the pressure, lines at one pressure are summed, and outside the table
  the nearest pressure holds. Not together with `REV` or `FORD`. `SRI`, `RORD`, `LT`, `HIGH`, `LOWMX`, `LOWSP`, `TROEMX`, `TROESP`,
  `MOLECULES` are rejected with a line number. No mechanism ships with rcfd;
  `python validation-data/fetch.py fetch gri-mech-30` downloads GRI-Mech 3.0 (licence status: citation requested,
  recorded as unverified in `docs/validation-data.md`).
  For propane, `python validation-data/fetch.py --manifest validation-data/f1683-c3mech-manifest.json fetch` downloads
  C3MechCore 4.2.0 (CC BY 4.0, a release candidate; 118 species). Of its files rcfd reads the `_IC` one.
  Its flame speeds of propane are above the measured ones, by 3 to 7 percent at 1 atm and 6 to 27 percent at 5 atm (ADR 1767).
* `reactor.type`: `constant_pressure`, `constant_volume` (need `end_time`), `plug_flow` (needs `length`, `velocity`),
  `flame` (needs `mechanism.transport`, see "Flat premixed flame"),
  `psr` (needs `residence_time`; optional `inlet_temperature`, default `temperature`, and `blowout`), `equilibrium`
  (`constraint` `TP`, `HP` (default) or `UV`).
* Trace amounts of an equilibrium: with exactly the oxygen of complete combustion and below about 600 K, mole fractions
  below about 1e-10 (O2, CO, H2, OH, NO) are not resolved. Read them as "none"; their digits depend on rounding
  (ADR 1674, F-1611). In rich or lean gas they are resolved.
* `energy`: `adiabatic` (default) or `isothermal`.
* `composition`: `{"mole": {...}}` or `{"mass": {...}}`.
* Batch output: `ignition_delay_max_dTdt` (time of the maximum dT/dt, null if the temperature rises by less than
  `ignition.temperature_rise`, default 400 K), `ignition_delay_temperature_rise`, final state; `--out` writes the
  accepted-step trajectory (decimated to `output_points`, default 200) with all mass fractions.
* PSR: pseudo-time integration finds the steady state, starting from the adiabatic equilibrium of the inlet mixture.
  `"blowout": {"tau_start": 0.01, "bracket": 0.05}` instead continues downwards in residence time (factor 0.9) and
  bisects until the burning/extinct residence times are within the bracket; burning means
  `T > T_in + 0.4 (T_eq - T_in)`.
* The integrator is the three-stage Radau IIA method (order 5, implicit, with step-size control), written for rcfd.
* `reactor.matrix` (`"auto"` by default, `"dense"`, `"sparse"`; only for `constant_pressure` and `constant_volume`) chooses how the linear
  systems of a step are solved. `"sparse"` takes the derivatives from the rate laws and skips the entries that are always zero; it gives
  the same ignition delay and is faster, about 5 times with the 53 species of GRI-Mech 3.0 and 10 times with 118 species. `"auto"` uses it above
  200 species, so that the digits of smaller cases do not change. One ignition delay with 878 species took about 10 seconds; with full matrices it had not ended after 90 minutes
  ([ADR 1785](adr/1785-f1730-registration-chemistry-with-hundreds-of-species-is-integrated-in-minutes.md)). `psr`, `plug_flow` and `flame` always use full matrices.

### Flat premixed flame (`"type": "flame"`, F-1556)

The steady flat flame that travels freely into the mixture given by `composition`, `temperature` and `pressure`. It needs a
transport file: `"mechanism": {"chemkin": "grimech30.dat", "thermo": "thermo30.dat", "transport": "transport.dat"}`, one species per
line with name, shape (0 atom, 1 linear, 2 bent), well depth in K, diameter in angstrom, dipole in debye, polarizability in cubic
angstrom and rotational collision number. The result has `flame_speed` (m/s, relative to the fresh gas), `flame_thickness` (m, from the
largest temperature gradient), `burnt_temperature`, the main burnt species, the number of `nodes` and the largest `residual`; `--out`
writes the profiles over `x`. The mixture must reach at least 200 K more at equilibrium, else it is refused as not burning.

`first_speed` (m/s, optional, 0.4 without it) is the speed with which the search begins. It sets the width of the first grid and changes
the result only within the error of the grid. A value below the speed of the flame makes a first grid that is too wide, and the search may
then take minutes; a value up to several times above it costs little. So give it for a fast flame such as hydrogen (2.5 m/s at 1 atm), or
write `"first_speed": "estimate"`: the search then begins from a speed that is estimated from the heat release and the conductivity of the
mixture. The estimate is too low for rich hydrogen (ratio 2), where a number is the better choice ([ADR 1776](adr/1776-f1691-registration-a-first-speed-for-the-flame-and-an-earlier-end-of-a-search-that-fails.md)).

The library also builds a table of speed, thickness and burnt state over pressure, unburnt temperature, equivalence ratio and share of
burnt gas in the fresh mixture, with a lookup and a text file (`rcfd_reactor::flame_table`). There is no command for the table yet.

Left out: heat loss, stretch, thermal diffusion and the effect of a dipole on the collision integral. In fresh gas hot enough to ignite
by itself the speed depends on the length of the domain and must not be used. How the speeds compare with measured ones is in
[ADR 1668](adr/1668-f1556-registration-flat-flame-with-full-chemistry-and-a-table-of-flame-speeds.md).

## `rcfd acoustics <surface.json> --observer x,y,z [--observer ...] [--times t0:t1:n] [--out <file.csv>]`

The command computes the far field of the Ffowcs Williams-Hawkings analogy, Farassat/Brentner formulation 1A, from a
permeable data surface in a medium at rest. The volume quadrupole is not included. Output columns: observer index, observer
time, thickness, loading and total acoustic pressure. Without `--times` the command writes the whole valid window (the span
of observer times whose retarded times lie inside the record) at the sample interval.

### Surface file

Format `rcfd-fwh-surface`, version 1:

```json
{"format": "rcfd-fwh-surface", "version": 1, "rho0": 1.2, "c0": 340.0, "t0": 0.0, "dt": 1e-4,
 "elements": [
   {"area": 0.01,
    "x0": [1, 0, 0], "n0": [1, 0, 0],
    "p": [..], "rho": [..], "u": [[ux, uy, uz], ..]}
 ]}
```

Per element:

* `area`;
* the position, either as `x0` (fixed) or `x` (one `[x,y,z]` per sample);
* the unit outward normal, as `n0` or `n`;
* optional surface velocity `v` per sample (zero if omitted; must stay subsonic);
* `p` (acoustic pressure p', Pa) per sample;
* `rho` (density perturbation) and `u` (fluid velocity) per sample, zero if omitted.

All series have the same number of samples (at least 8) on the uniform axis `t0 + i dt`. Observer times must keep every
retarded time three samples inside the record; the error message names the valid window.

## Where to go next

* [acoustics.md](acoustics.md): the moving-surface FW-H solver, rotor tones and noise metrics for fans.
* [validation-data.md](validation-data.md): how to fetch reference data such as the mechanism files.
