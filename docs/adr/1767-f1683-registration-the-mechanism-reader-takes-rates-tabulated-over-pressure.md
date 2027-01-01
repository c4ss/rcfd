# ADR 1767: F-1683 registration: the mechanism reader takes rates tabulated over pressure

Status: **REGISTERED 2026-12-31, written before any code of F-1683 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under version 10 of the [agent rules](../process/agent-rules.md). The brief is the lead's message of this day.
Builds on [ADR 1668](1668-f1556-registration-flat-flame-with-full-chemistry-and-a-table-of-flame-speeds.md) (F-1556, the flat flame); lands after it.

Size (agent): done; 2; 0; 0; 500000

## Why

No mechanism that rcfd can read covers a propane flame. The page of GRI-Mech 3.0 says of propane that "a minimal set of propane kinetics is included to model this species, as a minor constituent only".
C3MechCore 4.2.0 covers propane under CC BY 4.0, and rcfd refuses it at the keyword `PLOG`.

## What was read

| Source | What of it | Licence |
|---|---|---|
| Cantera documentation, "Rate constants", section on P-log, cantera.org/stable/reference/kinetics/rate-constants.html (read through a page summary with short quotes; no source code was opened) | the definition below; it cites Gou, Miller, Sun and Ju, "Implementation of PLOG function in Chemkin II and III" (2011), which was not read | open documentation |
| C3MechCore 4.2.0, github.com/C3Mech/C3Mech_reduced, commit 4cae7d072ead0a2d9494e5af34f1b83848c79fab | files, head comments, both README files | CC BY 4.0 |
| C3Mech 4.2.0-rc.3, github.com/C3Mech/C3Mech, commit c44ea80f437a9d93a0081145f54883c6e7ffb000 | README, USAGE_TERMS, `COMPILER/submodules.yaml`, source blocks | CC BY 4.0 |
| FFCM-2, web.stanford.edu/group/haiwanglab/FFCM2 | 21 pages of propane flame speeds and 62 of propane ignition: conditions, measured value, uncertainty | none seen; single values are cited |
| Dirrenberger and others, ASME GT2011-46312 | equation (1) and Table 2: fit of their own measured speeds | copyright ASME; the fit is cited |

A further paper with ignition delays of propane (Farhan 2023, CC BY) refused the automatic reader and is not used.

**"Release candidate"**, in the words of the authors (USAGE_TERMS): "Peer review of the associated ammonia manuscript has not been completed, and the model may change before the final release." So the open point they name is the ammonia chemistry. Version and checksum are pinned.

## What else the reader refuses in these files

A script of its own (Python, not committed) went through every line by the rules of `mech.rs` and `transport.rs`.

| | C3MechCore, `LEGACY/*_IC.MECH` | C3MechCore, main file | Petrol part of C3Mech (toluene, heptane, iso-octane) |
|---|---|---|---|
| Species, reactions | 118, 1020 | 118, 1003 | **4915, 20976** |
| Reactions with `PLOG`, lines | 215, 1671 | the same | 2572, 17366 |
| `LOWMX`, `LOWSP`, `TROEMX`, `TROESP` | none | 22 groups | 2 groups; the authors give a file without them |
| Thermodynamic and transport files | read as they are | the same | read as they are |
| Anything else refused | **nothing** | nothing | nothing found |

`PLOG` occurs only at reactions without a third body, never with `REV`, with ascending pressures and positive factors, and often with several lines at one pressure (61 and 580 reactions).

**The larger thing: the size of the petrol part.** The solvers here factorise dense matrices. One matrix of 4915 unknowns holds 193 MB; a flat flame needs about three for each of 150 grid points, 87 GB.
Reading that file is possible after this item; computing petrol flames with it is not. Petrol needs a reduced mechanism, and that is not part of this item.

## Design

**Definition.** For a reaction with rates `k_i(T) = A_i T^b_i exp(-E_i/RT)` at pressures `p_1 < ... < p_n`, and `p_i <= p <= p_(i+1)`:

    ln k(T, p) = ln k_i + (ln k_(i+1) - ln k_i) (ln p - ln p_i) / (ln p_(i+1) - ln p_i)

Below `p_1` the rate is `k_1`, above `p_n` it is `k_n`. Several lines at one pressure are summed first.

- **D1** `PLOG / p A b E /`, `p` in atm, `A` and `E` in the units of the file; several groups on one line are allowed. The three numbers of the reaction line are then not used. `Reaction` gets a field `plog`, empty for every other reaction.
- **D2** The pressure is that of an ideal gas at the given temperature and concentrations, `p = R T sum(c)`. So no signature changes, and reactors and flames need no change.
- **D3** The reverse rate follows from equilibrium as for every other reaction.
- **D4** Refused with the line number: `PLOG` with a third body, with `REV` or with `FORD`; a number of values other than four; a pressure or a factor that is not positive. The format allows negative factors if the sum stays positive. None of the files has one.
- **D5** Lines in any order of pressure are sorted.
- **D6** `LOWMX`, `LOWSP`, `TROEMX`, `TROESP` are refused as not supported, by name. Today the message is "unknown species 'LOWMX'".
- **D7** The files are fetched by `validation-data/fetch.py` with a manifest of their own, commit and checksum pinned. Nothing of them is committed. The manifest names the authors and the papers that they ask to cite.

A reaction with `plog` costs two to four exponentials more; without it nothing changes.

## Checks

File `crates/rcfd-reactor/tests/f1683_rates_over_pressure.rs`. R1 to R7 use small mechanisms written in the test; M1 to M4 need the fetched files and skip without them.

| Id | Check | Limit | Source | Estimate | Kind |
|---|---|---|---|---|---|
| R1 | four pressures, one of them with three lines, one with two: the rate at each pressure, at three points between each pair, and at 0.01 and 100 times the ends, at 500, 1000 and 2000 K, against the closed form computed in the test, relative | 1e-12 | definition | 1e-14 | code verification |
| R2 | the same table with its lines in another order | equal bits | D5 | exact | code verification |
| R3 | at the equilibrium of `equilibrium_tp` at 0.3, 3 and 30 atm the net rate over the forward rate | 1e-8 | detailed balance | 1e-10 | code verification |
| R4 | `A => B`, heat of reaction, constant volume, so that pressure rises with temperature across a node of the table: time to a rise of 400 K against the integral of `dT / (dT/dt)`, computed in the test with its own rate, relative | 1e-6 | closed form of the time as an integral | 1e-8 | code verification |
| R5 | a reaction without a third body, with one, and with falloff, without `PLOG`: rates against a copy of the former expressions in the test | equal bits | rule 3 | exact | unchanged default |
| R6 | every refusal of D4 and D6 names line and keyword | all | D4, D6 | all | code verification |
| R7 | `rcfd reactor` runs a case whose mechanism has `PLOG` and gives the bits of the library | equal | D1 | exact | code verification |
| M1 | C3MechCore, `_IC` file: 118 species, 1020 reactions, 215 with a table; largest element imbalance; every species has transport data | exact; 1e-6 | head of the file; survey | exact | code verification |
| M2 | six flame speeds of propane and air, table below | as listed | FFCM-2 | see below | validation |
| M3 | 22 ignition delays of propane, oxygen and argon, table below | at least 18 inside their own factor, and the geometric mean of computed over measured between 1/1.22 and 1.22 | FFCM-2 | see below | validation |
| M4 | wall time of one flame and one ignition delay, and the time of a table of 5 pressures, 4 temperatures and 7 mixtures that follows from it | none, reported | the brief | flame 30 to 120 s; table 1 to 5 h on one core | measurement |
| N1 | `baseline_hashes`, the existing tests of `rcfd-reactor` | pass, unedited | rule 3 | pass | unchanged default |

**M2.** Measured speeds with their stated uncertainty, which is the limit. Mixtures as printed there.

| Pages `fls_C3H8_...` | Pressure, temperature | Ratio 0.8 | Ratio 1.1 | Ratio 1.3 |
|---|---|---|---|---|
| 2_5, 2_10, 2_14 | 1 atm, 298 K | 29.35 ± 2.10 | 41.64 ± 2.09 | 33.28 ± 2.10 |
| 6_2, 6_5, 6_7 | 5 atm, 300 K | 16.33 ± 2.00 | 25.57 ± 2.00 | 20.51 ± 2.00 |

In cm/s; C3H8, O2, N2 in percent: 3.25, 20.33, 76.42; 4.42, 20.08, 75.50; 5.18, 19.92, 74.90. Each pressure has one test for each ratio, so that a miss stands alone.
As a second view, without a limit, the fit of Dirrenberger at 1 atm and 298 K, `42.9296 f^-0.3099 exp(-5.2477 (f - 1.1)^2)`: 28.7, 41.7, 32.1 cm/s.
Expected: within the limits at 1 atm. At 5 atm the authors of FFCM-2 themselves are 1.56 above and 1.98 below at 0.8 and 1.3, so a miss there would not surprise.

**M3.** Every propane point of Burcat and others (1971) that FFCM-2 lists for validation, so none is chosen by us. Constant volume, ignition at the steepest rise of pressure, which at constant volume and almost constant molar mass is the steepest rise of temperature; the test takes the pressure itself.

| Page | T, K | p, atm | C3H8, O2 in percent, rest Ar | Delay, us | Factor |
|---|---|---|---|---|---|
| 32_3 | 1352 | 9.48 | 3.22, 16.10 | 120 | 1.43 |
| 32_8 | 1262 | 8.27 | 3.22, 16.10 | 411 | 1.36 |
| 33_4 | 1442 | 2.50 | 1.60, 8.00 | 194 | 1.53 |
| 33_11 | 1355 | 2.25 | 1.60, 8.00 | 459 | 1.58 |
| 34_5 | 1436 | 8.20 | 0.48, 2.40 | 167 | 1.54 |
| 34_11 | 1373 | 7.63 | 0.48, 2.40 | 406 | 1.58 |
| 35_3 | 1364 | 9.08 | 1.60, 8.00 | 190 | 1.53 |
| 35_7 | 1326 | 8.64 | 1.60, 8.00 | 280 | 1.52 |
| 36_5 | 1339 | 10.42 | 3.85, 19.23 | 130 | 1.42 |
| 36_12 | 1235 | 8.89 | 3.85, 19.23 | 420 | 1.33 |
| 37_5 | 1476 | 8.12 | 0.80, 8.00 | 62 | 1.51 |
| 37_15 | 1346 | 6.96 | 0.80, 8.00 | 256 | 1.57 |
| 38_5 | 1506 | 7.85 | 0.84, 2.10 | 203 | 1.46 |
| 38_13 | 1432 | 7.23 | 0.84, 2.10 | 384 | 1.50 |
| 39_6 | 1456 | 7.27 | 0.41, 4.10 | 109 | 1.52 |
| 39_16 | 1372 | 6.60 | 0.41, 4.10 | 308 | 1.58 |
| 40_5 | 1475 | 8.46 | 1.60, 4.00 | 208 | 1.48 |
| 40_12 | 1396 | 7.70 | 1.60, 4.00 | 407 | 1.51 |
| 41_4 | 1376 | 8.43 | 0.41, 16.40 | 64 | 1.49 |
| 41_10 | 1287 | 7.51 | 0.41, 16.40 | 211 | 1.49 |
| 42_5 | 1395 | 9.00 | 0.80, 16.00 | 74 | 1.51 |
| 42_11 | 1340 | 8.41 | 0.80, 16.00 | 140 | 1.51 |

The factors are read as 95 percent bounds, as FFCM-2 uses them; with 22 points, one or two outside are then chance. 18 leaves room for four. The bound on the mean, 1.22, is the square root of a typical factor of 1.5, so one standard deviation:
the points come from one laboratory, whose common error does not average out. The model of FFCM-2 has 20 of 22 inside. No value of C3MechCore is known to us beforehand.

**What a miss means.** M2 and M3 judge the mechanism, our transport and our solver together. R1 to R4 judge the reader alone.

**Planted fault**, committed as a patch: interpolation in the pressure instead of its logarithm. R1 must fail. The planned second, the first of several lines at one pressure instead of their sum, is run by hand on the hosted run.

## Decision rule

- **done**: R1 to R7, M1 to M3 and N1 met, M4 reported, the planted fault caught.
- **partial**: M2 or M3 misses. The row becomes an ignored `*_known_miss` test with its limit.
- **todo**: one of R1 to R7, M1 or N1 misses.

## Not covered

- The falloff keywords of the main C3Mech files, `CHEB`, `SRI`.
- Any petrol result, and the reduction of a mechanism.
- Propane at engine conditions: the flame speeds end at 5 atm and 300 K, the delays at 1235 K. Below about 1000 K propane ignites in two stages; nothing here tests that.
- The use of the table in a flow (F-1515, F-1682).

## Open question for the maintainer

May rcfd's propane work rest on C3MechCore 4.2.0 although it is a release candidate? The lead asks once the reader takes it.

## Amendment 1 (2026-12-31, before any run)

- The number of propane ignition pages read on the site of FFCM-2 is 66, not 62.
- R1 takes its pressures four to a decade from 0.001 to 10000 atm. That holds every pressure of the table, three points between each pair and points up to 100 times beyond both ends.
- M4 stands in the output of M2 and M3, not in a test of its own.
- **D8, found while building.** Two more places copy a reaction and would have lost the table without a word: the JSON form of a mechanism and the scaling of a rate for sensitivities. Both now carry it. A mechanism without a table keeps its JSON bytes.
- **R8**, new: the JSON form reads back equal; a rate scaled by 2 is twice the rate within 1e-12; a mechanism without a table has no such key. Code verification.

## Amendment 2 (2026-12-31): the first run

Local, Windows, release build, four tests at a time with one thread each, at low priority on a busy machine. No limit is changed.

| Check | Result | Verdict |
|---|---|---|
| R1 | largest relative error 4.8e-15 (limit 1e-12) | met |
| R2 | equal bits | met |
| R3 | net over forward rate at most 2.3e-15 (limit 1e-8) | met |
| R4 | 9.5e-12 (limit 1e-6) | met |
| R5, R6, R7, R8 | as registered | met |
| M1 | 118 species, 1020 reactions, 215 tables, no imbalance of elements | met |
| M3, mean | geometric mean of computed over measured 1.162 (limit 1.22) | met |
| M3, single | 17 of 22 inside their factor, 18 registered | **missed** |

| M2 | Measured, cm/s | Computed | Verdict | Optimised FFCM-2, as printed on its pages |
|---|---|---|---|---|
| 1 atm, ratio 0.8 | 29.35 +- 2.10 | 31.27 | met | 28.59 |
| 1 atm, ratio 1.1 | 41.64 +- 2.09 | 42.95 | met | 39.66 |
| 1 atm, ratio 1.3 | 33.28 +- 2.10 | 35.68 | **missed** | 32.61 |
| 5 atm, ratio 0.8 | 16.33 +- 2.0 | 20.82 | **missed** | 17.89 |
| 5 atm, ratio 1.1 | 25.57 +- 2.0 | 29.51 | **missed** | 25.75 |
| 5 atm, ratio 1.3 | 20.51 +- 2.0 | 21.69 | met | 18.53 |

**What the misses are.** All six speeds are above the measurement, and all six are 8 to 17 percent above FFCM-2, a different mechanism in a different code. The five delays outside their factor are too long, by 1.58 to 1.78. No cause is shown. The reader is checked by R1 to R4 against closed forms, so the tables over pressure are read and used as defined. Open are the rates of the mechanism, our transport and our flame solver. ADR 1668 has misses of the same kind, two of them too fast and lean, with another mechanism. F-1604 compares the solver with another code on one mechanism and is the next step to tell them apart. Until then a table of flame speeds of propane from rcfd can be up to 27 percent too fast at 5 atm.

**M4, time.** One flame took 2 to 10 minutes on one thread, one ignition delay 19 seconds on average. A table of 5 pressures, 4 temperatures and 7 mixtures is 140 flames: about 1 to 6 hours on four threads. This is derived from the single flames, no table was run.

The missed rows are ignored tests named `known_miss`, with their limits. Proposed: `partial`. The planted fault and N1 wait for the hosted run.

Note to the sources: the paper on ignition delays of propane with a CC BY licence (Farhan 2023, not read) carries nothing here.

## Amendment 3 (2026-12-31): where the first run took place

The run of amendment 2 was made on a local machine. Test runs belong on the hosted runners; the limit of four threads that I took as leave was meant for something else. The results stand as a first look, and the pull request repeats every check on a hosted runner, with the mechanism fetched. If a hosted value differs, it is the one that counts.

## Amendment 4 (2026-12-31): the hosted repeat, and where the excess comes from

**Hosted run 52970018106** (Ubuntu 24.04, both mechanisms fetched) made every check of this record again, the known misses included: 13 passed, and the same 4 failed. Speeds and delays equal the local ones in every digit of the table of amendment 2. One flame took 67 to 205 seconds, one ignition delay 6 to 7 seconds, four tests at a time; 140 flames on four threads are then 40 minutes to 2 hours (derived).

**The cause is narrowed down.** F-1604 (ADR 1689) compared all six propane flames with Cantera on the same mechanism and the same transport model: rcfd is within 0.35 cm/s everywhere, against excesses of 1.2 to 4.5 cm/s. So the excess lies in the mechanism or in the measurement, not in the flame solver, the transport or the reader. The last question left open by amendment 2 is answered to that extent. F-1683 stays `partial`.
