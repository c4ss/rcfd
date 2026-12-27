# ADR 1628: F-1524 plan: the engine programme, one bore first, then three cylinders, with programmable running maps

Status: PLAN 2026-12-27. It registers no check and claims no capability. Nothing was built or run for it except scripts that read files and
do arithmetic. Every item below fixes its limits in its own registration before any code. Numbers marked **A** are assumptions of this plan.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, at origin/main 22f532716. Rules:
`docs/process/agent-rules.md`, version 10. It continues [ADR 1220](1220-engine-milestone-scoping-record.md) (candidates E1 to E27) and
changes the order of its stages; its evidence stands.

Size (agent): done; 0; 0; 6; 900000

## What the maintainer asked (2026-12-27)

> for the engine workflow - use a single bore that has optimised 4 stroke fuel and air intake and compression and strong power delivery from
> low revs then build it up into 3 cyls with power delivery measured, compliant to EURO6 on petrol. we want someone to be able to program in
> intensely efficient running programs alongside genuinely surprising power delivery

And, on "measured", the same day: "i meant simulated power that's okay". So no test bench is wanted or planned: "measured" means the
calculated torque and power curves, recorded and compared by the tools. Three rules of the same day hold too: meshes are free surfaces or
imported files, with no mesh builders; the Studio is only screens that Claude opens; Claude drives everything through `rcfd-mcp`.

## 1. The target

### What public engines reach

Brake mean effective pressure (BMEP) is torque per displacement, `4 pi T / V`, so engines of different size compare. BSFC is petrol burnt per
kWh at the crankshaft; lower is better. Sources S1 to S6 are listed at the end. The values are interpolated from the files or curves.

| Engine (all four-stroke petrol) | Cylinders, bore x stroke, compression | BMEP at 1500 rpm | Peak BMEP | Best BSFC | Source, and what it is |
|---|---|---|---|---|---|
| Honda 1.0 turbo, 2017 | 3, 73 x 78.7 mm, 10.0 | about 21.6 bar | 25.4 bar at 2250 | "240 g/kWh or less over a wide range" | S1 Table 1, Figs. 19 and 22; 1500 rpm read by eye |
| Honda 1.5 turbo (L15B7), 2016 | 4, stroke 89.4 mm, 10.6 | 16.5 bar | 19.9 bar | 223 g/kWh | S2, measured by the US EPA |
| Volvo 2.0 Miller, 2020 paper | 4, 82 x 93.2 mm, 12 | 19.0 bar | 19.1 bar | 218 g/kWh | S3, digitised by the EPA from a published map; that paper was not read |
| Geely 1.5 Miller, 2020 paper | 3, 82.5 x 93.4 mm, 13.1 | 11.7 bar | 18.1 bar | 190 g/kWh | S3, as above |
| Toyota 2.5, no turbo, 2018 | 4, 87.5 x 103.4 mm, 13.0 | 10.0 bar | 12.6 bar | 210 g/kWh | S3, measured by the EPA |

The table shows the choice: strong torque at 1500 rpm goes with a turbocharger and moderate compression, the best consumption with high
compression, and the engine that is best at one is not best at the other. The two running programs of section 3 work inside that trade.

### Proposed engine A, and two alternatives

| | **A: proposed** | B: without a turbocharger | C: small and strong |
|---|---|---|---|
| Bore x stroke | 75 x 90 mm (long stroke, ratio 1.20) | 75 x 90 mm | 73 x 79 mm |
| One cylinder; three | 398 cm3; 1193 cm3 | the same | 331 cm3; 992 cm3 |
| Compression ratio | 12.0 | 13.0 | 10.0 |
| Air | one turbocharger, about 1.7 to 2.0 bar absolute at 1500 rpm (calculated below) | none | one turbocharger |
| Valves | 2 in, 2 out, both camshafts variable | the same | the same |
| Intake closing | early or late (Miller) at high load, normal at low speed | late (Atkinson) at part load | normal |
| Fuel | direct injection, RON 95, stoichiometric | port injection | direct injection |
| BMEP at 1500 rpm | **20 bar** | about 10 bar | about 21 bar |
| Best BSFC | **220 g/kWh** | 215 g/kWh | 235 g/kWh |
| For | near the best of both rows of the first table | simplest; no turbocharger item; Euro 6 sets it no particle limit, Euro 7 does | strongest for its size |
| Against | knock and pre-ignition at low speed are the hard part | not "surprising" from low revs | burns more everywhere |

Reasons for A: a long stroke shortens the flame path and is the direction of the efficient engines above; 12.0 is the compression at which S3
still shows 19 bar at 1500 rpm; three cylinders of 0.4 litres suit a small car. Dimensions are **A**, not copied from one engine. Engine B
is not lost work: it is A with the turbocharger item left out.

### The target as numbers (yes or no)

| Quantity, engine A | One bore | Three cylinders | Where the number comes from |
|---|---|---|---|
| Torque at 1250 rpm, BMEP 14 bar | 44 Nm | 133 Nm | S3, Volvo: 13.7 bar |
| Torque at 1500 rpm, BMEP 20 bar (least acceptable 18) | 63 Nm (57) | 190 Nm (171) | between S1 and S3; above the 19.0 bar read at compression 12, so a stretch |
| Plateau: BMEP at least 20 bar | 1500 to 4000 rpm | the same | S1 to S3 are flat over about this range |
| Power | 28 kW at 5000 rpm | 85 kW at 5000 rpm (17.1 bar) | **A** |
| Best BSFC | not a target: friction of one cylinder is taken as a third of the engine's | at most 220 g/kWh (38 % efficiency) | S3 |
| BSFC at 2000 rpm, 2 bar | as above | at most 345 g/kWh | S1: 351 (Fig. 21); S4: 337 (p. 5) |
| Pedal step at 1500 rpm, 2 bar to 90 % of full torque | no meaning without the turbocharger | at most 1.5 s | **A**; no public number was found |
| Peak pressure; gas before the turbine | 120 bar; 950 deg C | the same | **A**; 950 from S1 p. 6 |

**The air it needs**, by hand: at 20 bar, 245 g/kWh and 14.6 kg of air per kg of petrol, the cylinder must hold 1.99 kg of air per m3 of
displacement, about 2.0 bar absolute at 40 deg C with a filling of 0.9. The L15B7 made 16.5 bar from a measured 1.40 bar (S2); in
proportion 20 bar takes 1.7. The three-cylinder engine then draws about 30 g/s at 1500 rpm and about 90 g/s at 85 kW. One compressor must cover
both, which is why the turbocharger is a design item and not a detail.

**The hard part, said now.** Pre-ignition of boosted engines is concentrated at 15 to 24 bar BMEP and 1500 to 2000 rpm (S5, p. 3): exactly the
wanted torque. It is random, depends on oil and deposits, and no calculation planned here predicts it. The program therefore holds a plain cap on
load at low speed, and the results say so. Ordinary knock is calculated.

### Three cylinders

Firing order 1-3-2, one firing every 240 degrees. Two things follow and are calculated, not assumed:

- **Pulses.** An exhaust event shorter than 240 degrees does not blow into the next cylinder, so a single turbine entry works; the intake runner
  length is tuned for low speed.
- **Balance** (from first principles, three equal throws at 120 degrees, spacing `a`, crank radius `r`, reciprocating mass `m`): the first- and
  second-order forces cancel, and a first-order rocking moment of amplitude `sqrt(3) m r w^2 a` remains. S1 (p. 3) took a counterweight ratio of 75 %
  and no balancer shaft; that is the starting point.

## 2. The method: a fast whole engine, fed by 3D calculations

| | Level 1: the whole engine, fast | Level 2: 3D flow |
|---|---|---|
| What | each cylinder is one or two well-mixed zones with moving volume; pipes are one-dimensional gas dynamics | the solvers of rcfd on free or imported meshes |
| Gives | torque, power, BSFC, knock, peak pressure, exhaust temperature, engine-out emissions, over the whole map | flow through valves, tumble, spray, flame, wall heat |
| Time | a converged point in seconds, 144 points in minutes (estimate below) | hours to days for one point |
| Used for | programs, optimisation, pedal steps, the drive cycle | the inputs of level 1, and checks of it at a few points |

Estimate: 3 m of pipe in 20 mm cells is 150 cells; one cycle at 1500 rpm is about 4000 steps; at an assumed 0.1 microseconds per cell and stage
that is 0.12 s, and 30 cycles to a periodic state about 4 s. 144 points on 16 threads: about one minute, allowed ten.

| Part of level 1 | First form | Open source read | Replaced or checked by level 2 |
|---|---|---|---|
| Volume, work | slider-crank, first law | first principles | no need |
| Gas properties | polynomials and equilibrium of `rcfd-reactor` (exist, F-112) | in the repository | no need |
| Valve flow | area by lift, discharge coefficient, compressible orifice, choked or not | S6, valve flow functions | port map from new:port-map; F-1498 for one valve |
| Heat release | Wiebe burn function | S6 p. 38 of the file | flame speed and tumble, F-1515, F-1500 |
| Wall heat | a general heat-transfer coefficient that holds the known ones as cases | S6 p. 39 | F-1518 |
| Knock | integral of `dt / tau` to 1, `tau` from pressure, end-gas temperature and octane number | S7 p. 5, Eqs. 1 and 2 | F-1516 |
| Friction | a correlation in peak pressure and speed; the source is still to be read | S1 Fig. 20 as a check (about 0.5 bar at 2000 rpm) | none |
| Pipes | Euler equations in ducts | F-1512, being started under ADR 1629 | F-1513 |
| Turbocharger | maps in closed form, shaft inertia, power balance | to be read by its item | none |

Weak points, to be repeated beside every result: burn duration and knock constants are calibrated, not predicted; S7 had to tune its knock model with a
multiplier over speed and load. Level 1 ranks programs and designs before it predicts absolute values.

**One bore alone has no turbocharger.** A single cylinder feeds a turbine badly, so the one-bore engine gets its intake and exhaust pressures as
given values, as a research cylinder would. Its torque curve is therefore "what the bore can do if the air is supplied"; whether a turbocharger can
supply it is answered by new:turbocharger. The two curves are always named apart.

### What happens to E1 to E27

| Items | Decision | Why |
|---|---|---|
| E1 F-1494, E2 F-1495 | finished; used as they are | reference reading and the metric formulas exist (ADRs 1221, 1222) |
| E3 F-1496 | finished, and the end of its line | `valve_axisym` is a mesh builder, which go; no item below uses it, its removal belongs to that work |
| E5 F-1499 | **now** | reports on any mesh; feeds the port map |
| E19 F-1512 | **now** | the pipes of level 1 |
| E9 F-1503 | **now, beside level 1** | turbulence in the variable-density solver is the longest chain of level 2 (`crates/rcfd-api/src/vd.rs` refuses it today) |
| E4 F-1498 | moves after the first torque curve; on an imported or free mesh | checks one valve; level 1 starts with an assumed discharge coefficient |
| E6 F-1500 | stays blocked on its data; its working half becomes new:port-map | the Darmstadt set is non-commercial and restricted (ADR 1220, question 3) |
| E7 F-1501 | waits for new:port-map | the goal becomes torque and BSFC from level 1, not the flow coefficient alone |
| E8 F-1502 | waits for E4 | useful only once E4 agrees |
| E10 F-1504, E11 F-1505 | after E9, same order | moving round bore; motored check of the cylinder model |
| E23 F-1516, E26 F-1519 | split: the zero-dimensional halves (knock integral, thermal NO) move into level 1 | both need only pressure and temperature; `pollutants.rs` exists |
| E21 F-1514, E22 F-1515, E24 F-1517 | after E9 | the 3D flame that replaces the burn function |
| E12 F-1506, F-252, E14 F-1507, E15 F-1508 | after E9; before any statement on particles | wall wetting decides particulates with direct injection |
| E18 F-1511, E20 F-1513 | when a 3D port must feel the pipes | not needed for level 1 |
| E16 F-1509, E17 F-1510 | late | the closing valve is the riskiest item and level 1 does not wait for it |
| E25 F-1518, E27 F-1520 | after E11 | wall heat first, then loads on parts |

**The first torque curve of one bore is the third item in a row**: new:engine-cycle, new:gas-exchange, new:first-torque-curve. No 3D
result, pipe or turbocharger is in front of it.

## 3. The running program

A program is one file that a person can read and Claude can edit: tables over engine speed and requested load, plus the limits. Sketch, not final:

```toml
# programs/daily.engine.toml
[grid]
speed = [800, 1000, 1250, 1500, 1750, 2000, 2500, 3000, 3500, 4000, 5000, 6000]   # rpm
load = [0, 1, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20]                                  # bar BMEP asked for
[modes.economy]                       # each entry: a constant, or a table over speed and load
spark = "maps/economy_spark.csv"      # degrees before top dead centre, by speed and load
lambda = 1.0
intake_cam = "maps/economy_in.csv"
exhaust_cam = "maps/economy_ex.csv"
injection_start = 300                 # degrees before top dead centre
injection_split = [1.0]
boost = "maps/economy_boost.csv"      # bar absolute; the throttle does the rest
[modes.surprise]
torque_reserve = 0.15                 # spark held back so that the turbine stays fast and torque is there at once
boost = "maps/surprise_boost.csv"
[blend]                               # share of "surprise" from what the driver does
pedal = [[0.0, 0.0], [0.6, 0.0], [0.9, 1.0]]
pedal_rate = [[2.0, 0.0], [6.0, 1.0]] # 1/s; the larger of the two shares counts
[idle]
speed = 850
[limits]                              # may be made stricter here, never looser than the engine's own
knock_integral = 0.9
peak_pressure = 120
turbine_inlet_temperature = 950
turbo_speed = 0.95                    # share of the permitted speed
load_cap_low_speed = [[1000, 10], [1250, 14], [1500, 20]]   # the pre-ignition cap
lambda_range = [1.0, 1.0]
```

| Question | Answer |
|---|---|
| What is "surprise" physically? | Torque that comes sooner, not a second peak: a reserve held by late spark, boost kept in hand, cams set for scavenging. It costs fuel while held, and the screen shows how much |
| Can two safe maps blend to an unsafe one? | Yes. So the check covers the blends at shares 0, 0.25, 0.5, 0.75 and 1 at every grid point, and the limiter works on the blended values during a run |
| What does a broken limit do? | The program is refused with the point, the limit and the value; a run that touches a limit reduces load and records it |
| Rich mixture for more power or cooler exhaust? | Not in either mode by default: a three-way catalyst needs lambda 1 (question 4) |
| Cylinder deactivation? | Left out at first: two of three cylinders fire unevenly, and one of three is a vibration question. The key is reserved and refused |
| Who proposes maps? | The optimisers of rcfd (`crates/rcfd-api/src/design`: NSGA-II, CMA-ES, surrogate). Point by point for the steady maps, then for the whole drive cycle; the person accepts, changes or rejects a map |

**Case file.** An engine case is a file with a table `[engine]` (bore, stroke, rod, compression, valves and lift curves, pipes, turbocharger, number of
cylinders, firing order) and `program = "programs/daily.engine.toml"`. It runs with the existing commands. An operating map is a run of many points;
a pedal step and a drive cycle are runs in time.

**Tools.** No new tool. The rule of ADR 1599 is that a new kind is a value of an argument:

| Need | Existing tool | Change of the request list |
|---|---|---|
| create, edit, check, run | the case tools, `validate_case`, `start_run` | the word "engine" beside "flow or solid" |
| maps, sweeps, optimiser | `design_run_operating_map`, `design_run_study`, `design_uq` | one evaluator name, `rcfd.engine` |
| show | `show_view` with `{version: 1, run}`, which takes the layout of the case's kind | none |
| one chosen map as a panel | `show_view`, a new panel kind | about 150 bytes |

Room: 176 of 99,200 bytes are left. The first two rows are estimated at 100 to 170 bytes, so the first phase just fits. What gives way after that
is the description of `validate_case` (3,161 characters, mostly a list of codes): the list goes to `docs/mcp-tools.md` and frees about 1,500 bytes.
That edits a golden file by removing text, so it needs the maintainer (question 5).

**Screens** (opened by Claude, no navigation of their own): torque and power over speed with the target line; the map over speed and load, coloured by
BSFC, knock margin, exhaust temperature or an emission, with the limits drawn; pressure over crank angle; two programs side by side with their difference; the
pedal step; the drive cycle in g/km against the limits. Each carries the line "calculated, not measured".

## 4. Euro 6, honestly

### What the law says (read in the EU texts L1 to L5)

| Limit, passenger car (category M), petrol | Euro 6 | Euro 7 |
|---|---|---|
| Carbon monoxide | 1000 mg/km | 1000 mg/km |
| Hydrocarbons, total; without methane | 100; 68 mg/km | 100; 68 mg/km |
| Nitrogen oxides | 60 mg/km | 60 mg/km |
| Particle mass | 4.5 mg/km, direct injection only (footnote 2) | 4.5 mg/km, no such exception |
| Particle number | 6.0 x 10^11 per km, direct injection only | 6 x 10^11 per km, counted as PN10, no such exception |
| Where | L1, Annex I, Table 2 | L2, Annex I, Table 1 |

| Question | Answer |
|---|---|
| Laboratory test | WLTP. For this car the cycle of class 3b: phases of 589, 433, 455 and 323 s (L3, Annex XXI, Sub-Annex 1, 3.4), 23.27 km when its speed tables are summed |
| Road test (RDE) | about 34 % urban, 33 % rural, 33 % motorway by distance, at least 16 km each, 90 to 120 minutes (L4, Annex IIIA, 6.2 and 6.3). The result is divided by 1 plus a margin of 0.10 for nitrogen oxides and 0.34 for particle number (L5, Table A11/2) |
| Does Euro 7 replace it? | **Yes, already for new types.** Since 29 November 2026 approval authorities refuse a new type of passenger car that does not meet Euro 7; from 29 November 2027 this holds for every new car; small-volume makers from 1 July 2030 (L2, Art. 10(4), (5), (9) and Art. 21). L1 is repealed on 1 July 2030 (Art. 20(1)) |
| So is Euro 6 the wrong target? | No: for petrol the numbers are the same. Euro 7 also limits the particles of port-injected engines, counts smaller particles, and adds on-board monitoring, longer life, brakes and tyres. No later amendment that moves the dates was found; that is a search, not a proof |

### What a calculation can and cannot give

| Quantity | How | Known weakness |
|---|---|---|
| NOx from the engine | thermal NO in the burnt zone of level 1 (`pollutants.rs`), later on the 3D flame | falls or rises steeply with temperature: trends good, absolute value uncertain |
| CO from the engine | equilibrium, frozen in the expansion | follows lambda; mixture differences inside the cylinder are missed |
| Unburnt hydrocarbons | crevices, oil film and wall film, as correlations | the weakest: mostly calibrated |
| Particles | a tendency only, from wall wetting and rich zones of the 3D spray | no number per km can be claimed from it |
| Catalyst (three-way) | temperature along the brick, oxygen storage, light-off, conversion over lambda | needs measured rates; the cold start dominates. An open thermal model was read in part (S8) |
| Particle filter | pressure drop and a filtration efficiency | a given efficiency, not a prediction |
| g/km | the car driven through the cycle on the engine map, with a cold start | an assumed car and road load |

**What the limits mean for this engine**, with an assumed car (1250 kg, drag area 0.62 m2, rolling resistance 0.009, driveline 0.92; all **A**): the
cycle takes 2.95 kWh at the crankshaft. The whole cycle may then emit 1.40 g of nitrogen oxides, 0.47 g/kWh; carbon monoxide 23.3 g, 7.9 g/kWh;
hydrocarbons 2.33 g, 0.79 g/kWh. So the catalyst and its first minute decide, not the engine alone.

**Never possible here: compliance.** It is a type approval of a vehicle by an approval authority, on tests with that vehicle (L2, Art. 7(1) and
Annex V). The wording to use, in every report and screen:

> Calculated below the Euro 6 limits: nitrogen oxides 41 of 60 mg/km (margin 32 %), carbon monoxide ... Calculated for an assumed car on the WLTC
> speed trace; not a test and not an approval. Particle number is not calculated.

The numbers in it are an example of form. "Compliant", "certified" and "meets Euro 6" are not used, and a row that is not calculated is said to be missing.

## 5. "Power delivery measured": what is recorded

All of these are calculated numbers of the model, and every table and screen says so.

| Recorded | How | One bore | Three |
|---|---|---|---|
| Torque and power over speed, full load | 1000 to 6000 rpm in steps of 250, against the target line of section 1 | yes | yes |
| Torque at 1250 and 1500 rpm, width of the plateau | from that curve | yes | yes |
| Response after a pedal step | time to 50 % and 90 % of full torque, torque and turbine speed over time | no | yes |
| Unevenness over the crank angle | instantaneous torque over 720 degrees; largest, smallest, mean, and the orders 0.5 to 6 | yes | yes |
| Rocking moment | closed form of section 1 | no | yes |
| Cost of a program | BSFC over the map and g/km over the cycle, both modes and their difference | map only | yes |

A comparison of two designs or programs uses the same grid, fuel and limits, and is stored in the design ledger with the engine file's hash.

Public data serve only to check the model:

| Data | Holds | Terms | Use |
|---|---|---|---|
| EPA test data, Honda L15B7 (opened) | nearly 200 steady rows and 70 high-load rows: torque, fuel, spark, lambda, cam phases, intake pressure, turbine inlet pressure and temperature. No cylinder pressure, no emissions | the paper is a work of the US government without copyright there (S2 p. 1); the EPA's web page allows free use for non-commercial, scientific and educational purposes | fetched when a test runs, nothing committed; **the first check of level 1** |
| EPA test data, Toyota 2.5 (opened) | about 170 rows of the same kind, with exhaust recirculation | as above | second check; engine B |
| TCC-III, Michigan (metadata read; the pages refuse automatic reading) | cylinder pressure, motored and fired with propane at 40 kPa and 1300 rpm; heat flux near the wall | CC BY 4.0, near-wall set CC0 (DataCite records) | cylinder model without load; not a petrol torque curve |

No open cylinder-pressure set of a petrol engine at 15 to 20 bar was found.

## 6. Items in order

Size: S a few days of one agent, M about a week, L several. "Ready" means that nothing must be approved or finished first.

| # | Item | Needs | Acceptance (registration may add, not loosen) | Size |
|---|---|---|---|---|
| 1 | new:engine-cycle: one closed cylinder: slider-crank, two gas zones, heat release, wall heat | ready | no heat, constant properties: `p V^gamma` constant to 1e-6; all heat at top dead centre: efficiency `1 - r^(1-gamma)` to 1e-6; first law over a cycle to 1e-8 | M |
| 2 | F-1512 (E19): pipe network | ready, started under ADR 1629 | as in ADR 1220; plus an end that takes the flow of a cylinder at each step | M |
| 3 | F-1499 (E5): port-flow reports on any mesh | ready, started under ADR 1624 | reports equal the library to 1e-12 | S |
| 4 | new:engine-data: fetch scripts and records for the EPA and TCC-III data | ready | the L15B7 row at 1502 rpm reads 196.5 Nm, 16.5 bar, 139.8 kPa intake; no data file committed; tests skip without it | S |
| 5 | new:engine-balance: forces, rocking moment and torque over the crank angle for 1 to 6 cylinders | ready | three at 120 degrees: first- and second-order force zero, moment `sqrt(3) m r w^2 a`, both to 1e-12; mean torque equals work per cycle over `4 pi` to 1e-10 | S |
| 6 | new:drive-cycle: a car on the WLTC on a given engine map | ready | 1800 s and 23 266 m from the tables of the law, to 1 m; constant speed against the closed form to 1e-10; a constant map returns its own g/km | M |
| 7 | F-1503 (E9): turbulence in the variable-density solver | ready | as in ADR 1220 | L |
| 8 | new:gas-exchange: valves by lift and discharge coefficient between the cylinder and two given pressures | 1 | mass over a cycle to 1e-10; choked and unchoked flow against the closed form to 1e-10; at vanishing speed the filling of the closed form to 1e-3 | M |
| 9 | **new:first-torque-curve: one bore, 1000 to 6000 rpm, with friction and knock** | 8, 4 | curve and BSFC in at most 60 s on one thread; energy to 1e-6; L15B7 calibrated on its 2000 rpm rows only, BMEP of the other high-load rows within 10 % in at least 80 % of them | M |
| 10 | new:engine-case: `[engine]` in the case file, run, evaluator `rcfd.engine` | 9 | file equals library to 1e-12; request list at most 99,200 bytes; no default changes | M |
| 11 | new:engine-screens: the screens of section 3 | 10 | each opens from one tool call on a stored run and shows "calculated, not measured"; values equal the run's | M |
| 12 | new:one-bore-pipes: intake and exhaust pipes on the bore | 9, F-1512 | pipes of vanishing length give item 9 to 0.1 %; half the cell size changes torque by less than 1 %; 144 points in at most 10 minutes on 16 threads | M |
| 13 | new:running-program: file, blending, limits, check | 10 | table nodes exact to 1e-12; five blend shares at all 144 points checked; each limit has a planted breach that is refused by name | M |
| 14 | new:program-optimiser: proposes the maps | 13, F-249 | at nine points within 0.5 % of a full sweep's best BSFC; no proposal breaks a limit | M |
| 15 | new:turbocharger: maps, shaft, wastegate or variable turbine | 12 | shaft power to 1e-6 per cycle; L15B7 boost at 1500, 2000 and 3000 rpm within a band registered before the run | L |
| 16 | **new:three-cylinders: 1-3-2 with shared pipes and turbocharger** | 15, 5 | three uncoupled cylinders give three times one to 1e-10; the full curve against the target of section 1, met or missed, with the spread between cylinders | M |
| 17 | new:pedal-step: response in time with a program | 16, 13 | time to 90 % changes by less than 2 % with half the step; both modes reported | M |
| 18 | new:engine-out-emissions: NO, CO, hydrocarbons, particle tendency | 9, F-222 | NO reaches its equilibrium at a held state to 1e-6; carbon, hydrogen, oxygen, nitrogen balance to 1e-10; trends over lambda and spark against a source read by the item | M |
| 19 | new:aftertreatment: three-way catalyst and particle filter | 18 | mass and energy to 1e-8; light-off against one open data set named before the run | L |
| 20 | new:euro6-margin: cycle in g/km with cold start, the sentence of section 4 | 6, 17, 19 | the six rows of the limit table, each calculated or said to be missing; no text says "compliant" | M |
| 21 | new:port-map: discharge coefficient and tumble of a free-form port on an imported mesh | F-1499, F-043 | six lifts; coefficient changes by less than 2 % between the two finest of three meshes; level 1 reads the table | L |
| 22 | F-1498, F-1504, F-1505, F-1514 to F-1520 and the others of section 2 | as there | as in ADR 1220 | L |

Items 1 to 6 can start at once and side by side; 7 too, if there is room. Items 8 and 9 are the critical path: they are started the day item 1 lands.
Level 1 is a new crate of the workspace, `rcfd-engine`, with no third-party crate; `rcfd-api` uses it. Where F-1512 puts the pipes is its choice, but
its ends must accept a boundary flow given by the caller at every step.

## 7. Open questions for the maintainer

None of them holds up items 1 to 9.

1. **Which engine?** (a) A: 75 x 90 mm, turbocharged, compression 12, target 20 bar at 1500 rpm; (b) B: the same without a turbocharger, more
   economical but only half the torque from low revs; (c) C: 1.0 litre, strongest for its size, burns more. Recommended: (a).
2. **How does the torque come so early?** (a) a turbocharger alone; (b) with an electric motor on its shaft or a 48 V one on the crank, which is quicker
   from the lowest revs but needs a battery model. Recommended: (a), and (b) as a later variant if the pedal step misses 1.5 s.
3. **Euro 6 or Euro 7?** For a new type of car Euro 7 already applies; for petrol its exhaust limits are the same numbers. (a) report against Euro 6 as asked, with
   a line that says what Euro 7 adds; (b) Euro 7 as the target. Recommended: (a).
4. **May the "surprise" mode run rich?** (a) never: always the mixture the catalyst needs; (b) for a few seconds at full pedal, with the emissions shown.
   Recommended: (a).
5. **Room in the request list** once the first phase has used the 176 bytes: (a) move the list of codes out of the description of `validate_case` into the
   documentation, which removes text from a golden file; (b) raise the limit of 99,200 bytes. Recommended: (a).
6. **Which car for the g/km?** (a) a small hatchback, 1250 kg, as assumed here; (b) values you name. Recommended: (a).

## Not covered

Durability, cold-start mixture, oil consumption, noise, pre-ignition, evaporation from the tank, and cost. The new items have no F-numbers yet.
No proposal file is committed: merged files are applied by a job, and F-1524 is not on the roadmap of main at this commit. The table of section 6
is the entry for the lead.

## Sources

Opened on 2026-12-27; no file is committed. Page numbers are those of the file.

| Key | Source |
|---|---|
| S1 | K. Maeyama et al., "Development of New 1.0 L I3 Gasoline Direct Injection Turbocharged Downsizing Engine", Honda R&D Technical Review 29(1), April 2017: Table 1 p. 2; Fig. 6 p. 3; Table 3 p. 6; Figs. 19, 20 p. 7; Figs. 21, 22 p. 8. `https://global.honda/en/technical-review/PDF/029-1/29-1_1e.pdf` |
| S2 | US EPA, 2016 Honda 1.5L L15B7 Engine Tier 2 Fuel: Test Data Package, version 2018-05 (sheets "Steady State", "High Load Initial"), and ALPHA Map Package, 02-04-19 (engine file); M. Stuhldreher et al., SAE 2018-01-0319, pp. 1, 2 |
| S3 | US EPA, ALPHA Map Packages (engine files): Toyota 2.5L A25A-FKS, 07-30-20; Volvo 2.0L VEP LP Gen3 Miller, 03-22-23; Geely 1.5L Miller GHE, 03-20-23. `https://www.epa.gov/vehicle-and-fuel-emissions-testing/combining-data-complete-engine-alpha-maps`. Best BSFC sought between 1200 and 4000 rpm; the lower heating values differ by up to 2 % |
| S4 | G. Conway et al., SAE 2018-01-1423, p. 5 (hosted by the EPA) |
| S5 | K. Rönn et al., "Low-speed pre-ignition and super-knock in boosted spark-ignition engines: A review", Prog. Energy Combust. Sci. 95 (2023) 101064, reprint of Aalto University, p. 3 |
| S6 | F. J. Zeleznik and B. J. McBride, "Modeling the Internal Combustion Engine", NASA Reference Publication 1094, 1985: burn function p. 38, heat transfer p. 39, valve flow function Eq. I-117a |
| S7 | D. Robertson et al., SAE 2018-01-0161, p. 5, Eqs. 1 and 2 (hosted by the EPA), citing Livengood and Wu and Douaud and Eyzat, whose papers were not read |
| S8 | J. Lock et al., SAE 2021-01-0597, Chalmers full text, searched, not read in full |
| L1 | Regulation (EC) No 715/2007, consolidated 2020-09-01, Annex I, Table 2 |
| L2 | Regulation (EU) 2024/1257 (Euro 7), Art. 7, 10, 20, 21, Annex I Table 1, Annex III Table 1 |
| L3 | Regulation (EU) 2017/1151 as published, Annex XXI, Sub-Annex 1, 3.3.2, 3.4 and Tables A1/7, A1/9, A1/11, A1/12 |
| L4 | Regulation (EU) 2017/1151, consolidated 2023-09-01, Annex IIIA, 6.2 and 6.3 |
| L5 | Regulation (EU) 2023/443, Annex, Table A11/2 |

The EU texts were read from the Publications Office (`https://publications.europa.eu/resource/celex/<number>`), because EUR-Lex refused automatic reading.
