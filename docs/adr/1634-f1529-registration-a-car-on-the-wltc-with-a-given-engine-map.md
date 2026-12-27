# ADR 1634: F-1529 registration: a car on the WLTC class 3b speed trace with a given engine map

Status: **REGISTERED 2026-12-27, written before any code of F-1529 and before any run of its checks.** Results go in addenda at the end.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/drive-cycle.md` ([the brief](briefs/drive-cycle.md)).
Rules: `docs/process/agent-rules.md`, version 10. The plan is ADR 1628, not on main yet; SI units as in ADR 1630.

Size (agent): done; 0; 0; 0; 150000

## Sources that were read

All opened on 2026-12-27 from the Publications Office of the EU, `https://publications.europa.eu/resource/celex/<number>`.

| Key | Source | Place | Used for |
|---|---|---|---|
| R1 | Commission Regulation (EU) 2017/1151, 32017R1151 | Annex XXI, Sub-Annex 1, 3.3.2 and 3.4; Tables A1/7, A1/9, A1/11, A1/12; Table A1/13 | the speed trace, its phases of 589, 433, 455 and 323 s, and the checksums of its speeds |
| R2 | Commission Regulation (EU) 2018/1832, 32018R1832 | the amendments (27)(a) to (ac) of Sub-Annex 1 | renames these phases to 3b and repeats the four checksums of class 3b, so the speeds still hold |
| R3 | R1 | Annex XXI, 3.2.10; Sub-Annex 4, 2.5.1; Annex IX, petrol E10 | dry air 1.189 kg/m3; rotating mass 3 % of the car; fuel 743 to 756 kg/m3 |
| R4 | Regulation (EC) No 715/2007, consolidated 2020-09-01, 02007R0715-20200901 | Annex I, Table 2, category M, positive ignition, with footnote 2 | the Euro 6 limits |
| R5 | Commission Decision 2011/833/EU, 32011D0833 | Articles 2, 4 and 6 | reuse |

**May the trace be reproduced?** Yes, by my reading. R5, Article 4: all documents "shall be available for reuse for commercial or non-commercial purposes", without application; Article 6 allows
the conditions to name the source and not to distort it. R1 is a document of the Commission published by the Publications Office. The exception of Article 2(2)(b), rights of third parties, is not claimed
anywhere in R1. So the 1801 speeds are committed as a table with their source. EUR-Lex's own legal notice did not answer an automatic request and was not read.

A script, not committed, read the four tables: 1801 speeds at 0 to 1800 s; the sums by phase are 11 140.3, 17 121.2, 25 782.2 and 29 714.9 km/h, equal to Table A1/13.
Their total 83 758.6 over 3.6 is 23 266.28 m.

## Design

**D1, trace.** Speeds at equal steps, straight lines between them. `Trace::wltc_class_3b()` reads the committed table; any other trace can be given.

**D2, road load.** In each step, with mean speed `v` and acceleration `a`: `F = c g m + rho S v^2 / 2 + m (1 + e) a`, no rolling resistance at rest. `F v` contains the change of kinetic energy exactly; the drag
work leaves out `S rho v dv^2 / 8` per second, which is zero at constant speed.

**D3, engine.** Gear `i` turns the engine at `w = v G_i / R`; a driving force asks for the torque `T = F R / (G_i eta)`. The highest gear is taken that turns the engine at least at the shift speed and has the torque under
the full-load line. Otherwise first gear if its speed is below the shift speed: the engine then turns at least at idle and the clutch slips, which costs its loss. If no gear has the torque, the one that comes nearest is
used at full load, and the second and the missing torque are counted: **the car did not follow the trace**, and the result says so. This is a plain rule, not the gear-shift procedure of the law (Sub-Annex 2).

**D4, no torque.** With `F <= 0` the brakes take the rest. In gear the fuel is cut if the car has fuel cut; below the shift speed the clutch is open and the engine idles. At rest it idles, or is off with stop-start.

**D5, map.** Tables over engine speed and torque in kg/s (particles per s for the number), bilinear between the nodes, with a full-load line. A speed outside the table is an error, never extrapolated. Emissions are
optional, by substance, and the map says whether they are measured before the catalyst or at the tailpipe.

**D6, result.** Distance, time, work at the crank, fuel in g/km and l/100 km, emissions per km, seconds at idle, with fuel cut and short of torque. Its text always says "calculated", "warm engine: the cold start is not covered" and
"not a test and not an approval". A tailpipe value that has a Euro 6 limit is written beside it with the margin, as "calculated below" or "calculated above the limit"; a value before the catalyst gets no limit; a
substance the map lacks is "not calculated". Particle limits are marked as holding for direct injection only.

**D7, defaults of the car**, all assumptions of the plan or of this record unless a source is named: 1250 kg, `S` 0.62 m2, `c` 0.009, `eta` 0.92, `e` 0.03 (R3), air 1.189 kg/m3 (R3), wheel radius 0.30 m, total ratios 13.5, 7.6, 4.9,
3.6, 2.85, 2.35, shift speed 1250 rpm, idle 850 rpm, fuel 750 kg/m3 (within R3), fuel cut on, stop-start off.

## Checks

File `crates/rcfd-engine/tests/drive_cycle_f1529.rs`. "Tolerances" is [tolerances.md](../process/tolerances.md).

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| A1 | duration; distance against 23 266 m | 1800 s exact; `<= 1` m | the acceptance | 0.28 m | 3.6 | code verification |
| A2 | the speeds of each phase summed, in tenths of km/h, against Table A1/13 | equal | R1 | equal | exact | code verification |
| A3 | constant 30, 50, 100 and 130 km/h, map linear in speed and torque and their product: fuel per km against the closed form, relative | `<= 1e-10` | the acceptance | 1e-14 | 10000 | code verification |
| A4 | the WLTC with a map of constant flow, without fuel cut: its own flow times 1800 s over the distance, for fuel and an emission, relative | `<= 1e-10` | the acceptance | 1e-14 | 10000 | code verification |
| A5 | the WLTC with a map of constant g/kWh: that times the work at the crank over the distance, relative | `<= 1e-10` | the acceptance | 1e-13 | 1000 | code verification |
| B1 | the WLTC: driving plus braking work at the wheel against rolling and drag work summed in the test, relative (the kinetic energy returns to zero) | `<= 1e-10` | tolerances, two routes | 1e-13 | 1000 | code verification |
| B2 | the gears at the speeds of A3 (3, 5, 6, 6), full throttle limits the choice, a car too heavy for its engine is counted as short and says so | as stated | D3 | as stated | exact | code verification |
| B3 | bilinear values at nodes and between them; a speed outside the table is refused | `<= 1e-12`; refused | D5 | 1e-16 | 10000 | code verification |
| C1 | the text: the three notes in every result; margin for a tailpipe value, none before the catalyst, "not calculated" for a missing one; never "compliant", "certified" or "meets" | as stated | the brief | as stated | exact | code verification |
| C2 | input without sense is refused by name | each refused | D1, D5, D7 | as stated | exact | code verification |
| V1 | work at the crank for the default car | reported | - | 2.94 kWh and the clutch loss; the plan has 2.95 | none (reported) | code verification |

**Mutation,** committed: the half in the drag is left out. A3 must fail. No scratch-copy mutations, since nothing runs on this machine.

**Decision rule.** Done if A1 to A5, B1 to B3, C1 and C2 hold and the mutation is caught; partial otherwise.

## Not covered

The cold start, which decides the emissions of a real test. The gear-shift procedure of the law, its test mass, its tolerances and corrections, hills, wind, the alternator and other loads, torque that changes
within a second, hybrid drive. No row is a validation: no car was measured, and nothing here says what an approval test would give.

## Addendum 1: state before the hosted run, 2026-12-27

Code, tests, the table and the mutation patch stand; no test has run yet. An independent Python script on the committed table found the four checksums of the law, 23 266.28 m, and for the default car and rule D3 2.944 kWh at
the crank, 0.24 % of it more than the work at the wheels over the driveline efficiency (the clutch). It asks for at most 212 Nm, 261 s at idle or rest and 438 s with fuel cut. The plan had 2.95 kWh.

Added beside the design: an idle speed outside the map is refused before the drive starts, whether the trace idles or not. `NOTICE` names the source and terms of the table.

The results and the roadmap entry follow when the pull request has run.
