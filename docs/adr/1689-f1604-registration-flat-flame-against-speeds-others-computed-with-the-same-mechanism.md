# ADR 1689: F-1604 registration: the flat flame against speeds that others computed with the same mechanism

Status: **REGISTERED 2026-12-27, before any run of its checks.** The lead accepted the checks, the limit and the reading table as proposed. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under version 10 of the [agent rules](../process/agent-rules.md).
Parent: [ADR 1668](1668-f1556-registration-flat-flame-with-full-chemistry-and-a-table-of-flame-speeds.md) (F-1556, `partial`).

Size (agent): done; 1; 0; 0; 200000

## Question

F-1556 misses the measured flame speed at ratios 0.8 (+1.56 cm/s), 0.9 (+1.27) and 1.2 (-1.73). A comparison with a measurement cannot tell a wrong mechanism from a fault in our transport.
A comparison with other codes that use the same mechanism, GRI-Mech 3.0, can: the mechanism cancels.

## Values computed by others (methane and air, GRI-Mech 3.0)

| Source | Pressure, inlet | Transport | 0.8 | 1.2 | 1.4 | 1.43 | 1.45 |
|---|---|---|---|---|---|---|---|
| A. GRI-Mech authors, target F2 | 1 atm, 300 K | not stated | | | | 12.46 | |
| B. Langer 2018, Cantera 2.3.0 | 1.0 bar, 300 K | mixture-averaged, **no** thermal diffusion | 26.86 | 32.85 | 13.67 | | 11.44 |
| B. same, FlameMaster | same | mixture-averaged, with thermal diffusion | 26.68 | 33.17 | 14.07 | | 11.64 |
| B. same, OpenSMOKE++ | same | same | 26.77 | 33.02 | 13.93 | | |
| B. same, Chemkin-Pro | same | same | 26.39 | 33.20 | 13.72 | | |
| B. same, Chemkin-II | same | same | 27.66 | 33.98 | 14.14 | | |
| C. CERFACS, Cantera | 1 atm, 298 K | not stated | 26.93 | 32.11 | 13.79 | | 11.56 |

All in cm/s. No multicomponent result was found and read. Where each was read:

- **A**: `combustion.berkeley.edu/gri-mech/version30/targets30/f2.html`, a printed number. The same pages give 37.92 at 0.98 (F1) and 16.94 at 0.67 (F3), both 1 atm and 300 K.
  Two warnings by the authors: the main page says "We have not examined transport uncertainties yet", and `flamecomment.html` says that many flame speeds *for GRI-Mech 1.2* had a wrong sign in the thermal diffusion term and may be a few percent low. Whether 3.0 is free of this is not said.
- **B**: R. Langer and others, "A Comparison of Numerical Frameworks for Modelling Homogenous Reactors and Laminar Flames", joint meeting of the German and Italian sections of the Combustion Institute, Sorrento 2018, `d-nb.info/1194183204/34`: table 2 and the text for the conditions and the transport, figure 1 for the speeds.
  The speeds are **not printed**: I took them from the coordinates of the vector figure with its own axis marks. At least 1200 grid points. The composition of the air is not stated; ours is 21 percent O2 and 79 percent N2.
- **C**: `www.cerfacs.fr/cantera/mechanisms/meth.php`, result file `GRI30_CH4-air_T298-P1.xml` of 2017, inlet velocity of each flame; about 230 grid points. The page says "1bar", the data file for ratio 1 holds 101325 Pa.

**Reading error of B: 0.02 cm/s.** In the figure 1 cm/s is 36.39 units and every coordinate is whole to about half a unit, which is 0.014 cm/s. A straight line through the four marks of the speed axis (10 to 40) meets each within 0.005 cm/s.
Every point lies on a round ratio, and the Cantera line has a corner exactly at 0.8, 1.2, 1.4 and 1.45, so nothing is interpolated.
The paper prints **no speed**, in the text or in a table, so the asked check on a printed speed is not possible. It prints two differences, and both come out of my reading:

| Printed | Read from the figure |
|---|---|
| Cantera 0.45 below the others at slightly rich mixtures | 0.45 below Chemkin-Pro and 0.44 below OpenSMOKE++ at 1.3 (but 0.60 below FlameMaster) |
| Chemkin-II up to 1.6 above the others | 1.61 above OpenSMOKE++ at 1.0 |

Differences do not show an error that shifts all curves alike; only the axis marks speak against one. The reading error is 4 percent of the limit of K1, so it decides K1 only if our difference lies between 0.43 and 0.47. Then the check still counts as met or missed by 0.45, and the results say that the reading could turn it.

No licence was seen on A, B or C. Only single numbers are quoted; no file or figure is copied into the repository.

## What the sources say already

At 1.2 the five codes of B give 32.85 to 33.98 cm/s, all below the measured 34.70 of F-1556, although their inlet is 2 K warmer. At 0.8 they give 26.39 to 27.66, all above the measured 25.30.
So other codes miss the measurement in the same direction as ours at both ratios. This makes a fault special to our code less likely as the cause. It does not show the mechanism as the cause: the codes also share the transport data and the mixture-averaged model.

**Seen before the limits were chosen:** our speeds at 1 atm and 298 K are 26.86 at 0.8 and 32.97 at 1.2. We have none at 1.4, 1.43 or 1.45. The limit below is therefore blind only for the rich ratios.

## Checks (fixed before any run)

- **K0, without data.** `fresh_mixture` gives CH4/O2 = ratio/2 and N2/O2 = 79/21 in moles at 0.8, 1.2, 1.4 and 1.45, within 1e-9 relative. By hand from CH4 + 2 O2. It is added because the curve is so steep, and it runs in every pull request.

- **K1, with a limit.** Our solver at 1.0 bar and 300 K, ratios 0.8, 1.2, 1.4 and 1.45, against Cantera in B, the only one with our transport model (mixture-averaged, no thermal diffusion).
  **Limit: 0.45 cm/s at each ratio.** Source: the text of B gives it as the largest difference of Cantera from the other codes apart from Chemkin-II, and says that most values differ by less than 0.2. It is a spread between codes, not a proven uncertainty.
  Left out of the limit: Chemkin-II, up to 1.6 cm/s above the others. The figure shows slightly more than the text in two places: 0.60 between Cantera and FlameMaster at 1.3, which is therefore not used, and 0.47 between Cantera and Chemkin-Pro at 0.8. The limit stays at the stated 0.45.
  The curve is steep: at 0.8, 1.2 and 1.4 a change of the ratio by 0.007 moves the speed by about 0.45 cm/s.
- **K2, no limit.** 1 atm and 300 K at 1.43, 0.98 and 0.67 against A. No source gives an uncertainty or the transport model for these values, so the difference is only reported.
- **K3, no limit.** Our known speeds at 1 atm and 298 K against C, reported: -0.07 at 0.8 and +0.86 at 1.2. The transport model of C is not stated.

## How the result is read

| K1 | Reading |
|---|---|
| met at all four | our transport adds no error that explains F-1556; what remains is the mechanism or the simplifications that all these codes share |
| missed, ours **lower** at 1.2 | our transport can explain part or all of the miss at 1.2 |
| missed, ours **higher** at 1.2 | our code differs, but this cannot explain a speed that is too low against the measurement |
| missed, ours **higher** at 0.8 | our code can explain part of the miss at 0.8 |
| missed, ours **lower** at 0.8 | our code differs, but this cannot explain a speed that is too high against the measurement; without it the miss there would be larger, so it hides part of the miss |
| missed **only** at 1.4 or 1.45 | our code differs on the very rich side, beyond the measured range of F-1556. It says nothing on the misses at 0.8 and 1.2, where the row "met" then holds for each of the two. Speeds above 1.2 are marked as not confirmed. Transport and a small difference in the ratio or the air are both possible causes there |

If several rows apply, all of them are reported.

A miss stays a miss: the limit is not moved, and F-1556 stays `partial` in every case.
**Estimate:** the warmer inlet and the lower pressure raise our speeds by about 1.6 percent, so about 27.3 at 0.8 (+0.4) and 33.5 at 1.2 (+0.6). A miss at 1.2 on the high side is therefore expected, and 0.8 is close to the limit. For 1.4 and 1.45 there is no estimate.

## What is built, and the next step

One new test file, `crates/rcfd-reactor/tests/f1604_flame_against_other_codes.rs`; no change of the solver. K0 runs always. The four rows of K1 and the row of K2 are ignored until their one run, which starts after pull request 1530 is on main, in the hosted gate with the GRI-Mech 3.0 files (seven flames). K3 needs no run.
All of F-1556's checks took 24 s, so the run is expected to stay under a minute. Rows of K1 that are met then lose their mark; missed ones become `known_miss`.

Planted fault: `f1604_flame_against_other_codes.mutation.patch` makes the mixture 1 percent too rich; K0 must fail. K1 cannot carry the fault, because the check of a pull request has no GRI-Mech files.

Only if K1 misses: a second registration that switches our three deviations from the transport source one at a time (dipole in the collision integral, term B of the conductivity, induced dipole).

**Decision:** `done` when the run is made and every K1 row and its reading are reported, met or missed. F-1604 is a comparison; it does not promise agreement.

## Not covered

Multicomponent transport and thermal diffusion in our solver (B finds that thermal diffusion lowers the speed by about 1 percent); other fuels; higher pressure; any statement on which reaction of the mechanism is wrong.

## Addendum 1 (2026-12-31, before any run): five atmospheres, propane, hydrogen, and what each cause predicts

**Why.** The first run of F-1683 (ADR 1767, amendment 2) gave six speeds of propane, all above the measurement: 3 to 7 percent at 1 atm, 6 to 27 percent at 5 atm. The lead asked for the comparison before pull request 1530 is in main, and for the predictions below. The checks K0 to K3 and their limits stay.

**A reference of our own making.** No published speed at 5 atm that names its transport model was found, and none for this propane mechanism. So Cantera 3.2.0 (Python wheel, BSD 3-Clause) is run on the hosted runner as a finished program; its source is not read. It gets the same mechanism files as rcfd, converted by its own tool. `validation-data/f1604_reference_flames.py` holds the settings. Air is 21 percent O2 and 79 percent N2; propane takes the mixtures of ADR 1767.

**What each cause predicts.** "Same model" is Cantera with mixture-averaged diffusion and no thermal diffusion, as in rcfd.

| Cause | What must be seen |
|---|---|
| A. The mechanism | rcfd equals the same model at 1 and 5 atm; both lie above the measurement by the same amount |
| B. Mixture-averaged instead of multicomponent diffusion | rcfd equals the same model; Cantera with multicomponent diffusion is lower by about the excess. Expected instead: 1 to 2 percent, about the same at 1 and 5 atm, largest for hydrogen |
| C. No thermal diffusion of light species | rcfd equals the same model; Cantera with thermal diffusion is lower by about the excess. Expected instead: about 1 percent for methane (source B), more for hydrogen, hardly more at 5 atm |
| D. Grid too coarse at 5 atm | our speed moves by percents when every interval is halved, and more at 5 than at 1 atm. Expected instead: below 0.1 percent at both, because the grid is refined by shares of the profile and not by a length |
| E. Domain too short | our speed moves when the domain is made three times as long. Expected instead: below 0.1 percent, because the domain is stretched with the thickness |
| F. Third-body, falloff or pressure tables wrong in rcfd | single reaction rates at a fixed state differ from Cantera; the difference of the speeds grows from 1 to 5 atm; methane with GRI-Mech 3.0 (falloff, no tables) shows it too if it is the falloff, propane alone if it is the tables |
| G. Our transport properties (dipole left out of the collision integral, term B, induced dipole) | conductivity or diffusivities at a fixed state differ from Cantera; the speeds differ by a similar share at 1 and 5 atm, and rich more than lean |

**Checks added.**

| # | Check | Limit | Source of the limit |
|---|---|---|---|
| K4 | rcfd against the same model: methane at 1.0 bar and 300 K (0.8, 1.2, 1.4, 1.45) and at 5 atm and 300 K (0.8, 1.1, 1.3); the six propane flames | 0.45 cm/s each | as K1 |
| K5 | the same for hydrogen and air, GRI-Mech 3.0, 300 K: 1 atm at 0.6, 1.0 and 2.0, 5 atm at 1.0 | 1.5 percent each | 0.45 cm/s of K1 as a share of the 30 cm/s it was stated for; the speeds are some 200 cm/s |
| K6 | our run of Cantera against the published Cantera of source B, four ratios | 0.2 cm/s each | text of B: most codes differ by less than 0.2 |
| K7 | our speed with every interval halved, and halved twice for methane; methane at 0.8 and propane at 0.8, 1 and 5 atm | 0.5 percent from the first halving | a quarter of the smallest excess at 5 atm, rounded down |
| K8 | our speed with the domain three times as long, the same four flames | 0.2 percent | well below K7 |
| K9 | net rate of every reaction at 900, 1500 and 2100 K, 1 and 5 atm, every species present in equal amounts, both mechanisms; the difference as a share of the larger of forward and reverse rate | 1e-3 | rounding of the gas constant in cal and of the atmosphere, about 1e-4, with room |
| K10 | conductivity and mixture diffusivities at the same states | none, reported | the formulas differ knowingly (cause G) |

If K6 fails, our use of Cantera is wrong, and K4 and K5 say nothing until that is found.
With multicomponent diffusion, and with thermal diffusion added, Cantera is run at: methane 0.8 at 1.0 bar and 5 atm, hydrogen 1.0 at 1 and 5 atm, propane 0.8 at 1 and 5 atm.

**Reading.** The excess of a flame over the measurement is split into: rcfd minus same model (our solver, transport or rates), same model minus the fullest model (what the simplification costs), and the fullest model minus the measurement (mechanism or measurement). Every part is reported for each flame. The cause of the excess at 5 atm is named only where one part holds more than half of it.
The computed speeds of rcfd at the six propane states and at methane 0.8 and 1.2 were known before the limits were chosen; nothing of Cantera was.

**If our solver is the cause,** the repair goes into F-1683, which is not in main, or into F-1556 while pull request 1530 is open.

**Where.** A branch that exists only for the run, hosted, Ubuntu 24.04. No test run on a local machine.

## Addendum 2 (2026-12-31): results of the first run, and what the miss of K6 asks for

Hosted run 52970018106 (Ubuntu 24.04), commit 473b3ff68, all rows with both mechanisms fetched. No limit is changed.

| Check | Result | Verdict |
|---|---|---|
| K0 | at most 4.4e-16 | met |
| K1, against the published Cantera 2.3.0 | 0.8: +0.4503; 1.2: +0.654; 1.4: +0.4523; 1.45: +0.335 (limit 0.45) | met at 1.45, **missed** at the other three |
| K2, no limit | 1.43: 12.47 against 12.46; 0.98: 37.07 against 37.92; 0.67: 16.97 against 16.94 | reported |
| K4, methane | differences -0.02 to +0.15 cm/s in seven flames at 1 bar and 5 atm | met |
| K4, propane | 1 atm: -0.33, -0.20, +0.26; 5 atm: -0.16, +0.02, +0.35 | met |
| K5, hydrogen | 1 atm at 0.6: 83.16 against 80.31, +3.5 percent (limit 1.5). At 1.0 our solver stopped: "not converged after 600 steps in time on 91 nodes"; the two rows after it did not run | **missed** |
| K6, our run of Cantera 3.2.0 against the published 2.3.0 | +0.40, +0.67, +0.30, +0.21 cm/s (limit 0.2) | **missed** at all four |
| K7 | halved: at most 2.3e-4; halved twice for methane: at most 2.1e-4; the same size at 1 and 5 atm | met |
| K8 | below 1e-11 | met |
| K9 | largest difference of a rate 1.4e-4 for propane, 2.7e-14 for methane, at 1 and 5 atm | met |
| K10, no limit | conductivity +0.2 to +0.6 percent; diffusivities at most 1.1 percent, largest for water | reported |

At 0.8 and 1.4, K1 is missed by 0.0003 and 0.0023 cm/s, less than the reading error of 0.02. As registered, that counts as missed.

**K6 comes first.** By the rule of addendum 1, K4 and K5 say nothing until its miss is explained. Two explanations can be tested:

1. The version. The release notes of Cantera 2.4.0 say "Add temperature dependence of rotational relaxation in transport calculations"; 2.3.0, which source B used, did not have it. rcfd and 3.2.0 do. It acts on the conductivity.
2. The grid. The documentation of Cantera shows one-sided differences for convection, so its speed can move with the grid. Ours had 357 to 409 nodes, source B at least 1200.

**Registered now, before the second run:**

| # | Check | Limit |
|---|---|---|
| K11 | Cantera 2.3.0 itself, on our files, repeats the published speeds at the four ratios | 0.2 cm/s |
| K12 | Cantera 2.4.0, the same flames: the shift from 2.3.0 is reported | none |
| K13 | Cantera 3.2.0 on a grid three times as fine (slope and curve 0.01 instead of 0.03): methane at 0.8 and 1.2 at 1 bar, 0.8 at 5 atm; propane 0.8 and 1.3 at 1 and 5 atm; all four hydrogen flames. rcfd is then compared with this grid under the limits of K4 and K5 | K4: 0.45 cm/s, K5: 1.5 percent |
| K14 | our hydrogen flames, started from a speed guess of 2.5 instead of 0.4 m/s, and with every interval halved | 0.5 percent from the halving |

If K11 is met and K12 shows the shift, the miss of K6 is a change between versions and not our use, and K4 and K5 count. If K11 is missed, K6 stays unexplained and so do they.
K5 stays missed as registered: the default start did not find the flame. K14 asks whether the start or the equations are at fault.

## Addendum 3 (2026-12-31): second run, the reading, and a start that finds the flame

Hosted runs 52975756055 (rcfd and Cantera 3.2.0) and 52976482490 (Cantera 2.3.0 and 2.4.0). No limit is changed.

**K11 met, K12: the miss of K6 is explained.** Speeds in cm/s, methane, 1.0 bar, 300 K:

| Ratio | Published, 2.3.0 | Our run of 2.3.0, about 1000 nodes | 2.4.0, about 1000 nodes | 3.2.0, about 1000 nodes | rcfd |
|---|---|---|---|---|---|
| 0.8 | 26.86 | 26.90 | 27.12 | 27.13 | 27.31 |
| 1.2 | 32.85 | 32.99 | 33.26 | 33.28 | 33.50 |
| 1.4 | 13.67 | 13.76 | 13.91 | not run | 14.12 |
| 1.45 | 11.44 | 11.50 | 11.61 | not run | 11.77 |

With the grid size of source B (at least 1200) the old version repeats its published speeds within 0.14. On 342 to 410 nodes it misses at 1.2 (+0.34). From 2.3.0 to 2.4.0 the speed rises by 0.12 to 0.27, in the version whose notes name the temperature dependence of rotational relaxation; that this one change is the reason was not tested alone. So K4 and K5 count. The misses of K1 compare rcfd with a version that lacks a part of the model; they stay misses.

**K13, rcfd against the fine reference:** methane +0.18, +0.22 and, at 5 atm, +0.14 cm/s; propane at 0.8 and 1.3: -0.03 and +0.30 at 1 atm, +0.05 and +0.32 at 5 atm. All met.

| Hydrogen | rcfd | Fine reference | Difference | K14, halving |
|---|---|---|---|---|
| 1 atm, 0.6 | 83.13 | 81.18 | +2.4 percent, **missed** (limit 1.5) | 2.0e-4 |
| 1 atm, 1.0 | 233.9 | 232.9 | +0.4 percent, met | 1.1e-4 |
| 1 atm, 2.0 | 301.8 | 301.5 | +0.1 percent, met | 4.2e-5 |
| 5 atm, 1.0 | 196.1 | 193.6 | +1.3 percent, met | 5.4e-5 |

At 0.6 the reference itself still moves with its grid: 80.31 on 346 nodes, 81.18 on 898, and its burnt gas warms by 9 K. That explains a part; the rest is open. The speeds of rcfd at 1.0, 2.0 and 5 atm come from a first speed of 2.5 m/s, not from the default.

**Reading, by the split of addendum 1,** in cm/s, propane at ratio 0.8:

| | rcfd minus same model | Same model minus fullest model | Fullest model minus measurement | Excess |
|---|---|---|---|---|
| 1 atm | -0.33 | +0.33 | +1.93 | +1.92 |
| 5 atm | -0.16 | +0.06 | +4.59 | +4.49 |

The last part holds more than half at both pressures. At the four other propane states rcfd is within 0.35 of the same model, against excesses of 1.2 to 3.9; the fullest model was not run there. **The excess for propane lies in the mechanism or in the measurement, not in our solver, our transport or our rates.** Causes B to G are excluded as the main cause: multicomponent diffusion changes the propane speeds by +0.1 to +0.2, thermal diffusion takes away 0.2 to 0.4, grid and domain give 0.02 percent and nothing, and no single rate differs by more than 1.4e-4. For hydrogen the simplification does matter: thermal diffusion takes away 8 percent.

**Which mechanism next (no run, no item yet).** FFCM-2, 96 species. Its own pages print, for the same six states, 28.59, 39.66, 32.61, 17.89, 25.75 and 18.53 cm/s, all inside the measured uncertainty; C3MechCore is outside at three. Two things stand in the way. The model has no licence that I found: the MIT licence in its repositories is that of the web page theme. It also has two reactions with `SRI`, which the reader refuses. And it was fitted to these very measurements, so agreement would show that rcfd repeats its authors' numbers, not that they are right.
To judge the measurement, speeds from a burner with a flat flame would help, because they need no correction for stretch. Goswami and others measured propane up to 4 atm, doi 10.1016/j.fuel.2015.11.013 (abstract seen, paper not read).

**A fault for the user, found by K5:** with the default start, hydrogen and air at ratio 1.0 ends in "not converged after 600 steps in time". Decision: `solve` keeps its first start; only if that finds no flame does it try 4, 16 and 1/4 times the first speed. A case that has a solution today keeps every bit. If all fail, the error is that of the first start, and it takes up to four times as long to come.

| # | Check, registered before its run | Limit |
|---|---|---|
| K15 | hydrogen and air at ratio 1.0, 1 atm, from the default start, against the flame from 2.5 m/s | found, and within 0.1 percent |
| K16 | the closed-form flame of ADR 1668 (C1), started from 1/64, 1/16, 1/4, 1, 4 and 16 times its exact speed; runs in every pull request | found, and within 1e-3 of the exact flux |
| K17 | methane at 0.8 and 1.2, 1.0 bar, default start | the bits of the second run: 27.310 and 33.504 cm/s as printed there |

Planted fault, `f1604_start.mutation.patch`: the other starts repeat the first. K16 must fail.

## Addendum 4 (2026-12-31): K16 missed at first, and why

Hosted run 52982940723: K16 was **missed** at 1/16 and 16 times the exact speed; the other four starts met it (at most 3.1e-5). The run stopped there, so K15 and K17 did not run.

**Cause.** Addendum 3 tried other speeds only when the first grid had no solution. The flame at 1/16 failed on 93 nodes, hydrogen on 91: these are refined grids, so the first grid was solved and the search failed later. At 16 times the speed the list held no small enough factor.
**Repair.** The whole search is repeated from the other speeds, and 1/16 joins the list: 4, 16, 1/4, 1/16. In the worst case the error now comes after five searches. The checks and limits stay.

## Addendum 5 (2026-12-31): third run, and the decision

Hosted run 52983314586, Ubuntu 24.04, commit 4b5663d4f before the branch was set on a new base; the files of `rcfd-reactor` are the same.

| # | Result | Verdict |
|---|---|---|
| K15 | hydrogen at ratio 1.0 from the default start: 2.3399 m/s, from 2.5 m/s: 2.3395 m/s, 0.02 percent apart | met |
| K16 | all six starts find the flame, at most 3.1e-5 from the exact flux | met |
| K17 | 27.3102698775425 and 33.50373391498198 cm/s, every digit as in the first run | met |
| Planted fault | K16 fails, at 1/16 and 16 | caught |

K15 took 6 minutes on the hosted runner, nearly all of it in the search from the default start that finds nothing. Who knows that a flame is fast gets the answer sooner with a larger `speed_guess`; the case file has no key for it yet.

**Decision:** `done`, as registered: the run is made and every row of K1 and its reading are reported. The misses stay as `known_miss`: K1 at 0.8, 1.2 and 1.4, K5 and K13 for hydrogen at 0.6, and K6. By the table of the first registration, K1 is missed on the high side at 0.8 and at 1.2; the old version of the reference explains most of it, and against the version with the same model all four are within 0.16.
F-1556 stays `partial`. Its two misses at 0.8 and 0.9, too fast, are now shared by Cantera with the same mechanism at 0.8. The one at 1.2, too slow, is too: Cantera 3.2.0 differs from rcfd there by 0.02 to 0.22 cm/s.
