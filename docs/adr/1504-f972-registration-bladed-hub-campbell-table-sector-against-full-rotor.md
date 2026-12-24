# ADR 1504: F-972 registration: the Campbell table of the bladed hub at speed, one sector against the full rotor

Status: **REGISTERED 2026-12-24, written before any code of F-972 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief `docs/adr/briefs/f972-cyclic-campbell.md` ([the brief](briefs/f972-cyclic-campbell.md)) and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f972-cyclic-campbell` on a301e221b ("the base"), scratch folder `E:/projects/cfd/w49i-work/f972-scratch`.

Size (agent): done; 0; 2; 0; 190000

## The problem

[ADR 1118](1118-f406-registration-fan-rotor-campbell-bladed-hub-blade-passing.md) (F-406) took one clamped blade to speed and compared the bladed hub with its full rotor at rest only. The bladed hub at speed, with and without the Coriolis term, was not computed. The maintainer made it a headline item ([ADR 0779](0779-f875-registration-a-simulation-milestone-for-the-structure-and-vibration-of-a-fan-rotor.md), question 2, option (b)).

**Do the open points of F-406 touch this item?** F-406 is partial for one row, the response at a tenth of the first frequency (BP2): a forced response, not used here. Its control NC2 missed because the stiff hub hardly couples the blades. That does touch this item: the frequencies of one blade mode at the four indices lie close together, so a comparison of sorted lists alone would say little about the index. Row IX below answers it. The Coriolis term, neglected in F-406, is the second table here. That there is no measured blade stays open (F-1205).

## Design

No library code is planned. `RotatingSector` (F-500, [ADR 0407](0407-f500-registration-rotating-modes-of-a-cyclic-sector.md)) gives the table without the Coriolis term, its `whirl_campbell` (F-499, [ADR 0411](0411-f499-registration-coriolis-gyroscopic-whirl-modes.md)) the table with it. `WhirlSolver::Sparse` (F-506, [ADR 0427](0427-f506-registration-sparse-whirl-lanczos.md)) has no size limit. If a defect of the library shows, it is reported, and repaired only by an amendment.

**D1, the model.** The sector of ADR 1118 D3, copied into the new test: 7 sectors, a Hex8 hub ring held at its bore, the Tet10 blade tied to it, E 2.5e9 Pa, nu 0.38, density 1300 kg/m3. The heavy record uses F-406's coarse mesh: blade [12, 2, 8], hub [2, 12, 16]. The fast test uses blade [6, 1, 4], hub [1, 6, 8]. The full rotor is `full_rotor` of the sector with the same materials, bore and tie.

**D2, the equations.** Table A: (K + Omega^2 (K_s - M_p) - omega^2 M) phi = 0, K_s the stress stiffness of the centrifugal pre-stress at 1 rad/s and M_p the spin softening. Table B adds i omega G, G = 2 Omega C (ADR 0411 D1). The full rotor computes its own pre-stress.

**D3, speeds.** Heavy record: 0 to 4000 rpm in steps of 500 rpm, 9 speeds; 4000 rpm is the maximum of F-406. Fast test: 0, 2000 and 4000 rpm.

**D4, options.** Three modes per index, tolerance 1e-12, backward residual test, as in F-406; in table B `coriolis` on and the sparse solver.

**D5, what is compared.** As in F-406: at each speed the cut-off f_c is the smallest third sector frequency over the indices (in table B the lower of the two waves of a pair), and every sector frequency below f_c (1 - 1e-6) counts: once for k = 0; in table A twice for k = 1 to 3; in table B each wave once. The full rotor is solved for two modes more than that number n.

**D6, the index of a full mode.** With v_j the mode on sector j turned back by j 2 pi/7, the part of index m is c_m = 7^(-1/2) sum_j exp(-2 pi i j m/7) v_j; the shares |c_m|^2 / sum |v_j|^2 add up to 1 (Parseval). The share of diameter k is that of m = k and m = -k together. A full mode belongs to the diameter with the largest share. So each diameter has its own full list, compared with the sector's list of that index.

**D7, crossings.** Engine orders 1 to 7, by the library's `crossings` of each family. The list gives the nodal diameter (the index), track, order, speed, frequency and whether the order excites that diameter (order mod 7 is k or 7 - k, ADR 0407 D3). By hand: orders 1 to 7 excite the diameters 1, 2, 3, 3, 2, 1, 0. The comparison list comes from the full rotor: its frequencies of each diameter, sorted at each speed, joined over the speeds, with the same crossing formula.

## Checks

Rows with "A, B" hold for both tables. The fast test makes them on its mesh, the two ignored heavy tests (one per table) on the coarse mesh of F-406.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| S0 | the sector | the blade root lies inside the hub sector and every root node is projected | as said | ADR 1118, HB0 | met | exact | code verification |
| A1 | sector against full rotor, table A | every speed: equal count below the cut-off; per diameter equal counts and the largest relative difference of the frequencies | equal; 1e-6 | acceptance | equal; 5e-10 (ADR 1118, HB1) | 2000 | code verification |
| B1 | the same, table B | as A1 | equal; 1e-6 | acceptance | equal; 1e-9 | 1000 | code verification |
| IX | every index | A, B: the smallest largest share of D6 over all full modes compared | >= 0.9 | first principles: above 0.5 the diameter is unique | 1 - 1e-6 | 1e5 in the remainder | code verification |
| R1 | bits at rest | sector eigenvalues of `RotatingSector` at speed 0, tables A and B, and of the first column of table A, against `modal_analysis_harmonic` called as F-406 calls it | bit for bit | acceptance | met | exact | unchanged default output |
| R2 | the sector is F-406's | heavy: f(k = 0), f(k = 1) and the cut-off at rest against 185.798880, 185.799444 and 1269.207986 Hz | 1e-6 Hz | the digits printed in ADR 1118, addendum 1 | 5e-7 (rounding) | 2 | code verification |
| L0 | from rest to the maximum | no loss of stiffness at any speed, and every track has a frequency at every speed | none | acceptance | met | exact | code verification |
| X1 | every crossing listed | A, B: the sector's list against the full rotor's list of D7, per diameter and order: count, speeds | equal; 1e-6 relative | acceptance, carried through the crossing formula | equal; 1e-9 | 1000 | code verification |
| X2 | nodal diameter | A, B: the flag "excites" against the hand list of D7 for every crossing | equal | first principles | met | exact | code verification |
| X3 | report | the sector solved at each listed crossing speed with an excited diameter: its frequency against order times speed | reported | interpolation error, no limit in the acceptance | A 1e-6, B 5e-4 | none (reported) | solution verification |
| N1 | negative control | the sector without spin softening against the full rotor with it, 4000 rpm, table A: largest difference | >= 1e-5 | ten times A1 | 1e-2 | 1000 | code verification |
| N2 | negative control | the sector without the Coriolis term against the full rotor with it, 4000 rpm, table B: largest difference | >= 1e-5 | ten times B1 | 1e-4 to 1e-2 | 10 | code verification |
| P1 | the page | `docs/structural-solver.md` names the test, both tables, the crossings and the limits below | present | the lead's brief | met | exact | code verification |

Arithmetic made beforehand: 4000 rpm is 418.88 rad/s, Omega^2 = 1.755e5; the first mode has omega^2 = 1.363e6. Leaving out the softening changes omega^2 by Omega^2 times the in-plane share of the mode, so f by up to 6 %. Coriolis couples different modes only (phi^T C phi = 0 for a real mode), so its effect is of second order: with coupling c and a second mode at about three times the frequency, about 0.03 c^2 in f. The index splits at rest are 3.0e-6 between k = 0 and k = 1 and 1.5e-5 over all indices (ADR 1118), above the limit 1e-6. So a wrong index is seen by A1 as well as by IX.

## Mutations

On a scratch copy, each against the fast test. M1 is committed as `crates/rcfd-api/tests/si_fan_rotor_speed_f972.mutation.patch`.

- M1: `RotatingSector::modes` uses the operator at rest: A1 must fail.
- M2: the whirl solve of a sector uses the harmonic rows of index k - 1 for k >= 2: B1 must fail.
- M3: `engine_order_excites` without the case e + k = N: X2 must fail.

## Heavy runs

Two, on a hosted gate branch of my own (Windows), one per table, each made once. Estimated from the 22 s of F-406's test at rest: A under half an hour, B one to two hours.

## Decision rule

Done if S0, A1, B1, IX, R1, R2, L0, X1, X2 and P1 hold in the fast test and in both heavy records. A missed N1 or N2 is recorded with its limit and does not change the acceptance, but is named in the note. Otherwise partial.

## Not covered

No measured blade, so nothing is validated (F-1205). The mesh is coarse; mesh convergence is not studied. The hub is tied, not meshed conformingly. No damping, no forced response, no mistuning, no bearing or shaft flexibility: the bore is held. The material is nominal.

## Amendment 1 (2026-12-24): row R2 compared with the wrong quantity

Written after the fast test and the first hosted run of both heavy records (run 51570717119), and committed before the corrected run.

In that run R2 missed in both records: 1.2692e-3 Hz against the limit 1e-6 Hz. Every other row was met. The cause is in this registration, not in the solver. R2 takes 1269.207986 Hz as the smallest third sector frequency f_c. The test of F-406 prints under the name "cut-off" the value f_c (1 - 1e-6) (`let cut = f_c * (1.0 - 1e-6)`), and ADR 1118 copied that. The run gave f_c = 1269.2092551507 Hz, and 1269.2092551507 (1 - 1e-6) = 1269.2079859 Hz, which rounds to the recorded number. The difference of 1.2692e-3 Hz is that factor.

**R2, corrected:** heavy: f(k = 0), f(k = 1) and f_c (1 - 1e-6) at rest against 185.798880, 185.799444 and 1269.207986 Hz; limit 1e-6 Hz as before; source as before; estimate 5e-7 by rounding. The outcome is known from the arithmetic above, so the corrected row is a check of the record, not a prediction.

The comparison as first registered stays as the ignored test `f406_cut_off_reference_known_miss`, with its limit. Both heavy records are run once more on the hosted runner with the corrected row, since a record that fails at its end is no record; the numbers of the first run are reported beside the second. No other row, limit or computation changes.

Heavy runs: three to four in place of two.

## Addendum 1 (2026-12-24): results

Fast test on the shared machine, release profile; heavy records on the hosted runner (windows-latest). Run 1 is 51570717119, run 2, after amendment 1, is 51577550564. Both runs give the same digits in every row and every table entry except R2.

| Id | Limit | Fast test | Heavy A | Heavy B | Met |
|---|---|---|---|---|---|
| S0 | as said | 33 of 33 projected | 113 of 113 | 113 of 113 | yes |
| A1, B1 counts | equal | equal | equal (14 modes at each speed) | equal (14) | yes |
| A1, B1 | 1e-6 | 2.16e-10 (A), 2.44e-10 (B) | 5.73e-10 | 6.60e-10 | yes |
| IX | >= 0.9 | 1.000000 | 0.9999999 | 0.9999998 | yes |
| R1 | bit for bit | equal | equal | equal | yes |
| R2, first form | 1e-6 Hz | not made | 1.2692e-3 | 1.2692e-3 | **no** |
| R2, amendment 1 | 1e-6 Hz | not made | 2.97e-7 | 2.97e-7 | yes |
| L0 | none | none | none | none | yes |
| X1 count | equal | 16 (A), 28 (B) | 16 | 28 | yes |
| X1 speeds | 1e-6 | 1.29e-10, 1.77e-10 | 4.13e-10 | 5.80e-10 | yes |
| X2 | equal | equal | equal | equal | yes |
| X3 | reported | A up to 6.8e-5, B up to 4.4e-3 | up to 4.5e-6 | up to 3.5e-4 | reported |
| N1, N2 | >= 1e-5 | 2.19e-2, 6.36e-5 | 2.44e-2 | 6.66e-5 | yes |
| P1 | present | present | | | yes |

The full rotor has 17731 nodes and 53193 equations. The heavy tests took 373 s (A) and 415 s (B) in run 2, and at most 1.3 GB.

**What the tables show.** Speed raises the first blade mode by 10 % (185.80 to 205.04 Hz at 4000 rpm). The Coriolis term lowers it by 6.7e-5 of its value at 4000 rpm and parts the two waves of a diameter by about 1e-6 (diameter 1: 205.028447 and 205.028633 Hz). So it is not important for this stiff-hubbed rotor. The four diameters stay within 1.6e-5 of each other, so all crossings of one order lie within 0.06 rpm. Which one is excited is decided by the diameter, not by the speed.

**Two limits of the lists.** The compared frequencies are those of the first two blade modes at each diameter; the third gives the cut-off, as in F-406. The flag "excited" speaks of the diameter: with the Coriolis term it does not say which of the two waves the order drives.

X3: the crossing speeds of table B carry the error of a straight line over 500 rpm, up to 3.5e-4 in frequency. That is larger than the effect of the Coriolis term itself. A shift between the two lists of crossings is therefore not a Coriolis effect; the tables at the same speed show that effect.

### Mutations

Each on a scratch copy, against the fast test.

| Mutation | Caught by | Measured |
|---|---|---|
| M1, operator at rest (committed patch) | A1, X1 | 8.10e-2, 5.34e-2 |
| M2, whirl solve with the rows of index k - 1 for k >= 2 | B1, X1 | 1.14e-5, 9.35e-6 |
| M3, no case e + k = N | X2, both tables | flags differ |

### Table A: stress stiffening and spin softening

| Diameter | rpm | first blade mode, Hz | second, Hz | third, Hz |
|---|---|---|---|---|
| 0 | 0 | 185.798880 | 583.550509 | 1269.209255 |
| 0 | 500 | 186.117726 | 583.734690 | 1269.611321 |
| 0 | 1000 | 187.070438 | 584.286822 | 1270.816038 |
| 0 | 1500 | 188.645748 | 585.205666 | 1272.818974 |
| 0 | 2000 | 190.825520 | 586.489178 | 1275.612802 |
| 0 | 2500 | 193.585649 | 588.134525 | 1279.187366 |
| 0 | 3000 | 196.897161 | 590.138120 | 1283.529797 |
| 0 | 3500 | 200.727435 | 592.495660 | 1288.624637 |
| 0 | 4000 | 205.041420 | 595.202171 | 1294.453992 |
| 1 | 0 | 185.799444 | 583.550156 | 1269.224566 |
| 1 | 500 | 186.118291 | 583.734337 | 1269.626645 |
| 1 | 1000 | 187.071008 | 584.286467 | 1270.831398 |
| 1 | 1500 | 188.646325 | 585.205308 | 1272.834397 |
| 1 | 2000 | 190.826109 | 586.488816 | 1275.628311 |
| 1 | 2500 | 193.586251 | 588.134157 | 1279.202986 |
| 1 | 3000 | 196.897781 | 590.137746 | 1283.545553 |
| 1 | 3500 | 200.728076 | 592.495279 | 1288.640554 |
| 1 | 4000 | 205.042084 | 595.201782 | 1294.470095 |
| 2 | 0 | 185.800714 | 583.549326 | 1269.258407 |
| 2 | 500 | 186.119565 | 583.733506 | 1269.660512 |
| 2 | 1000 | 187.072292 | 584.285632 | 1270.865347 |
| 2 | 1500 | 188.647628 | 585.204467 | 1272.868480 |
| 2 | 2000 | 190.827436 | 586.487966 | 1275.662583 |
| 2 | 2500 | 193.587610 | 588.133296 | 1279.237502 |
| 2 | 3000 | 196.899178 | 590.136870 | 1283.580367 |
| 2 | 3500 | 200.729519 | 592.494386 | 1288.675720 |
| 2 | 4000 | 205.043580 | 595.200870 | 1294.505667 |
| 3 | 0 | 185.801738 | 583.548625 | 1269.284995 |
| 3 | 500 | 186.120591 | 583.732804 | 1269.687121 |
| 3 | 1000 | 187.073327 | 584.284927 | 1270.892018 |
| 3 | 1500 | 188.648676 | 585.203757 | 1272.895257 |
| 3 | 2000 | 190.828503 | 586.487248 | 1275.689506 |
| 3 | 2500 | 193.588703 | 588.132569 | 1279.264614 |
| 3 | 3000 | 196.900301 | 590.136132 | 1283.607709 |
| 3 | 3500 | 200.730679 | 592.493635 | 1288.703334 |
| 3 | 4000 | 205.044782 | 595.200103 | 1294.533596 |

### Table B: with the Coriolis term

Two values are the two waves of the diameter.

| Diameter | rpm | first blade mode, Hz | second, Hz | third, Hz |
|---|---|---|---|---|
| 0 | 0 | 185.798880 | 583.550509 | 1269.209255 |
| 0 | 500 | 186.117534 | 583.734238 | 1269.610730 |
| 0 | 1000 | 187.069669 | 584.285012 | 1270.813670 |
| 0 | 1500 | 188.644002 | 585.201591 | 1272.813632 |
| 0 | 2000 | 190.822379 | 586.481923 | 1275.603261 |
| 0 | 2500 | 193.580667 | 588.123171 | 1279.172375 |
| 0 | 3000 | 196.889859 | 590.121739 | 1283.508061 |
| 0 | 3500 | 200.717294 | 592.473314 | 1288.594812 |
| 0 | 4000 | 205.027875 | 595.172909 | 1294.414677 |
| 1 | 0 | 185.799444 / 185.799444 | 583.550155 / 583.550156 | 1269.224566 / 1269.224566 |
| 1 | 500 | 186.118089 / 186.118110 | 583.733883 / 583.733886 | 1269.625960 / 1269.626148 |
| 1 | 1000 | 187.070218 / 187.070259 | 584.284653 / 584.284661 | 1270.828843 / 1270.829219 |
| 1 | 1500 | 188.644548 / 188.644611 | 585.201227 / 585.201238 | 1272.828771 / 1272.829336 |
| 1 | 2000 | 190.822925 / 190.823011 | 586.481554 / 586.481569 | 1275.618391 / 1275.619148 |
| 1 | 2500 | 193.581215 / 193.581324 | 588.122796 / 588.122813 | 1279.187519 / 1279.188469 |
| 1 | 3000 | 196.890412 / 196.890545 | 590.121356 / 590.121376 | 1283.523242 / 1283.524389 |
| 1 | 3500 | 200.717855 / 200.718014 | 592.472922 / 592.472944 | 1288.610054 / 1288.611401 |
| 1 | 4000 | 205.028447 / 205.028633 | 595.172507 / 595.172532 | 1294.430002 / 1294.431553 |
| 2 | 0 | 185.800714 / 185.800714 | 583.549326 / 583.549326 | 1269.258407 / 1269.258407 |
| 2 | 500 | 186.119361 / 186.119386 | 583.733052 / 583.733056 | 1269.659806 / 1269.660037 |
| 2 | 1000 | 187.071498 / 187.071549 | 584.283818 / 584.283827 | 1270.862747 / 1270.863211 |
| 2 | 1500 | 188.645843 / 188.645921 | 585.200385 / 585.200398 | 1272.862787 / 1272.863485 |
| 2 | 2000 | 190.824242 / 190.824347 | 586.480703 / 586.480720 | 1275.652574 / 1275.653508 |
| 2 | 2500 | 193.582561 / 193.582695 | 588.121933 / 588.121953 | 1279.221921 / 1279.223095 |
| 2 | 3000 | 196.891794 / 196.891957 | 590.120478 / 590.120502 | 1283.557918 / 1283.559335 |
| 2 | 3500 | 200.719280 / 200.719475 | 592.472028 / 592.472055 | 1288.645057 / 1288.646721 |
| 2 | 4000 | 205.029921 / 205.030150 | 595.171594 / 595.171623 | 1294.465386 / 1294.467303 |
| 3 | 0 | 185.801738 / 185.801738 | 583.548625 / 583.548625 | 1269.284995 / 1269.284995 |
| 3 | 500 | 186.120394 / 186.120405 | 583.732351 / 583.732353 | 1269.686479 / 1269.686581 |
| 3 | 1000 | 187.072546 / 187.072569 | 584.283116 / 584.283119 | 1270.889548 / 1270.889753 |
| 3 | 1500 | 188.646913 / 188.646947 | 585.199679 / 585.199685 | 1272.889758 / 1272.890066 |
| 3 | 2000 | 190.825340 / 190.825386 | 586.479991 / 586.479998 | 1275.679757 / 1275.680169 |
| 3 | 2500 | 193.583692 / 193.583750 | 588.121212 / 588.121221 | 1279.249359 / 1279.249877 |
| 3 | 3000 | 196.892963 / 196.893035 | 590.119748 / 590.119758 | 1283.585653 / 1283.586279 |
| 3 | 3500 | 200.720494 / 200.720580 | 592.471285 / 592.471296 | 1288.673133 / 1288.673868 |
| 3 | 4000 | 205.031188 / 205.031289 | 595.170836 / 595.170848 | 1294.493846 / 1294.494692 |

### Crossings, table A

"Direct solve" is X3. Orders 1 to 3 have no crossing up to 4000 rpm.

| Order | Nodal diameter | Track | Speed, rad/s | rpm | Hz | Excited | Direct solve |
|---|---|---|---|---|---|---|---|
| 4 | 0 | 0 | 308.703583 | 2947.90 | 196.526805 | no |  |
| 4 | 1 | 0 | 308.704669 | 2947.91 | 196.527496 | no |  |
| 4 | 2 | 0 | 308.707116 | 2947.94 | 196.529054 | no |  |
| 4 | 3 | 0 | 308.709084 | 2947.95 | 196.530307 | yes | 2.62e-6 |
| 5 | 0 | 0 | 241.861271 | 2309.61 | 192.467084 | no |  |
| 5 | 1 | 0 | 241.862076 | 2309.61 | 192.467725 | no |  |
| 5 | 2 | 0 | 241.863890 | 2309.63 | 192.469168 | yes | 4.49e-6 |
| 5 | 3 | 0 | 241.865350 | 2309.64 | 192.470330 | no |  |
| 6 | 0 | 0 | 199.343322 | 1903.59 | 190.358850 | no |  |
| 6 | 1 | 0 | 199.343966 | 1903.59 | 190.359466 | yes | 1.97e-6 |
| 6 | 2 | 0 | 199.345419 | 1903.61 | 190.360853 | no |  |
| 6 | 3 | 0 | 199.346588 | 1903.62 | 190.361969 | no |  |
| 7 | 0 | 0 | 169.752202 | 1621.01 | 189.118315 | yes | 2.00e-6 |
| 7 | 1 | 0 | 169.752742 | 1621.02 | 189.118915 | no |  |
| 7 | 2 | 0 | 169.753957 | 1621.03 | 189.120270 | no |  |
| 7 | 3 | 0 | 169.754936 | 1621.04 | 189.121360 | no |  |

### Crossings, table B

| Order | Nodal diameter | Track | Speed, rad/s | rpm | Hz | Excited | Direct solve |
|---|---|---|---|---|---|---|---|
| 4 | 0 | 0 | 308.735409 | 2948.21 | 196.547066 | no |  |
| 4 | 1 | 0 | 308.736374 | 2948.22 | 196.547680 | no |  |
| 4 | 1 | 1 | 308.736601 | 2948.22 | 196.547825 | no |  |
| 4 | 2 | 0 | 308.739057 | 2948.24 | 196.549388 | no |  |
| 4 | 2 | 1 | 308.738777 | 2948.24 | 196.549210 | no |  |
| 4 | 3 | 0 | 308.740933 | 2948.26 | 196.550582 | yes | 1.25e-4 |
| 4 | 3 | 1 | 308.740809 | 2948.26 | 196.550504 | yes | 1.25e-4 |
| 5 | 0 | 0 | 241.946394 | 2310.42 | 192.534823 | no |  |
| 5 | 1 | 0 | 241.947131 | 2310.42 | 192.535409 | no |  |
| 5 | 1 | 1 | 241.947265 | 2310.43 | 192.535516 | no |  |
| 5 | 2 | 0 | 241.949092 | 2310.44 | 192.536970 | yes | 3.45e-4 |
| 5 | 2 | 1 | 241.948927 | 2310.44 | 192.536839 | yes | 3.45e-4 |
| 5 | 3 | 0 | 241.950504 | 2310.46 | 192.538094 | no |  |
| 5 | 3 | 1 | 241.950431 | 2310.46 | 192.538036 | no |  |
| 6 | 0 | 0 | 199.390937 | 1904.04 | 190.404319 | no |  |
| 6 | 1 | 0 | 199.391535 | 1904.05 | 190.404890 | yes | 2.40e-4 |
| 6 | 1 | 1 | 199.391623 | 1904.05 | 190.404975 | yes | 2.40e-4 |
| 6 | 2 | 0 | 199.393081 | 1904.06 | 190.406367 | no |  |
| 6 | 2 | 1 | 199.392972 | 1904.06 | 190.406263 | no |  |
| 6 | 3 | 0 | 199.394216 | 1904.07 | 190.407450 | no |  |
| 6 | 3 | 1 | 199.394167 | 1904.07 | 190.407404 | no |  |
| 7 | 0 | 0 | 169.801542 | 1621.49 | 189.173284 | yes | 2.89e-4 |
| 7 | 1 | 0 | 169.802052 | 1621.49 | 189.173851 | no |  |
| 7 | 1 | 1 | 169.802115 | 1621.49 | 189.173922 | no |  |
| 7 | 2 | 0 | 169.803342 | 1621.50 | 189.175289 | no |  |
| 7 | 2 | 1 | 169.803264 | 1621.50 | 189.175202 | no |  |
| 7 | 3 | 0 | 169.804302 | 1621.51 | 189.176359 | no |  |
| 7 | 3 | 1 | 169.804268 | 1621.51 | 189.176320 | no |  |

### Checks run beside

`si_fan_rotor_f406` 4 passed, its 2 known misses ignored; `docs_site` 2 passed; clippy of the new test clean. No library file changed.

Size (actual): done; 0 (one amendment); 4 heavy tests in 2 hosted runs; 0; about 190000

**Decision: done.** Every row of the decision rule holds. R2 holds in its corrected form; its first form is on record as a miss of the registration.

### For the lead: roadmap entries

> Status: done

> Note: ADR 1504, 2026-12-24, done: the bladed hub of F-406 from rest to 4000 rpm in 9 speeds, one cyclic sector against the full rotor of 53193 equations on the coarse mesh: for every nodal diameter 0 to 3 the largest relative difference is 5.7e-10 with stress stiffening and spin softening and 6.6e-10 with the Coriolis term (limit 1e-6), the diameter of each full mode found from its own shape; at rest the sector has the bits of F-406's call; 16 crossings of engine orders 4 to 7 without and 28 with the Coriolis term are listed with their nodal diameter (orders 1 to 3 have none up to 4000 rpm), equal to the full rotor's within 5.8e-10; hosted run 51577550564 (windows-latest). One reference row (R2) was registered against the wrong quantity and corrected by amendment 1, its first form kept as a known miss. Verification on one coarse mesh; nothing is validated against a measured rotor (F-1205).
