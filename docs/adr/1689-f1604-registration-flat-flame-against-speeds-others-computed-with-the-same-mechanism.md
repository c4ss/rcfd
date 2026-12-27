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
