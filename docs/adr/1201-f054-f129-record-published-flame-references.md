# ADR 1201: F-054 and F-129, the published flame references read (record)

Status: RECORDED 2026-12-16, a record of sources read. It registers no check and sets no limit; it writes no code.

Written by Claude Opus 5.5 (`claude-opus-5-5`), a subagent started by a controller of the lead, on the branch
`f054-flame-reference-reading` from e00384be4, answering the brief
[docs/adr/briefs/f054-flame-reference-reading.md](briefs/f054-flame-reference-reading.md) (part 1 of
[ADR 1200](1200-f054-f129-combustion-scoping-record.md)), under the rules `docs/process/agent-rules.md`, version 6. The
controller relayed on 2026-12-16 the maintainer's answers to ADR 1200: question 3, no TNF file and no extract is
committed, a manifest entry and a fetch script instead; question 1, the lift-off clause is split into its own item. This
record follows those answers.

All files were downloaded on 2026-12-16 into new empty folders of the scratch folder
`E:/projects/cfd/w49i-work/f054-flame-reference-reading-scratch` and read with `python -I` scripts kept apart, or with
`pdftotext -layout` and page images. Nothing in the tables below is taken from anything other than the file and place named.

## Sources

| # | Source | Address | Bytes, SHA-256 | Read |
|---|---|---|---|---|
| S1 | TNF Workshop archive page, Sandia/TUD piloted CH4/air flames | https://tnfworkshop.org/data-archives/pilotedjet/ch4-air/ | 59026, `fce6c09708639e73...3f245c4c` | whole page text |
| S2 | R. S. Barlow, J. H. Frank, "Piloted CH4/Air Flames C, D, E, and F - Release 2.1", Sandia, 15 June 2007 (SandiaPilotDoc21.pdf) | https://tnfworkshop.org/wp-content/uploads/2019/02/SandiaPilotDoc21.pdf | 204895, `4e748acd113f3d72...87209f72` | all 12 pages; page images of p. 3 |
| S3 | Scalar archive pmCDEF.zip (153 entries, 31330774 bytes unpacked) | https://tnfworkshop.org/wp-content/uploads/2019/02/pmCDEF.zip | 8053410, `83089b2f0bb59101...a1258dc4` | `pmD.stat/DCL.Yfav`, `DCL.Yave`, `D15.Yfav`, `D30.Yfav`, `D45.Yfav` |
| S4 | TNF archive index pages: data-archives, simplejet, pilotedjet, bluffbod, swirlflames, hydrogen-flames | https://tnfworkshop.org/data-archives/ and the pages it links | not kept | page text, searched for "lift" and "vitiat" |
| S5 | R. Cabra, "Turbulent Jet Flames Into a Vitiated Coflow", NASA/CR-2004-212887, March 2004 | https://ntrs.nasa.gov/api/citations/20040042477/downloads/20040042477.pdf | 8903757, `0053430f88c653b1...a837d33d` | front matter, section 6.2.1 with Table 6.2 (p. 124 to 125), sections 8.1 and 8.2 (p. 173 to 175) |
| S6 | GRI-Mech 3.0 `thermo30.dat` (manifest `gri-mech-30`) | via `validation-data/fetch.py fetch gri-mech-30` | 17346, checksum verified by fetch.py | lines 10 to 13, 26 to 29, 58 to 61, 66 to 69, 194 to 197 |
| S7 | NIST-JANAF Thermochemical Tables, tables C-067, O-029, N-023, C-095, H-064 (.txt), C-067.html, credits janbanr.html, background.html, help.html | https://janaf.nist.gov/tables/ and https://janaf.nist.gov/ | in the manifest entry | rows 298.15, 2000, 2200, 2400 K |
| S8 | O. A. Marzouk, "Adiabatic Flame Temperatures for Oxy-Methane, Oxy-Hydrogen, Air-Methane, and Air-Hydrogen Stoichiometric Combustion ...", Eng. Technol. Appl. Sci. Res. 13(4) (2023) 11437-11444, doi:10.48084/etasr.6132 | arXiv:2503.11826, https://arxiv.org/pdf/2503.11826 | 812165, `a272398ef457c7a4...8f76b8bc` | whole text; page image of p. 11439 |
| S9 | Y. Zhu, F. Liu, W. A. Sirignano, "Numerical Investigation of Diffusion Flame in Transonic Flow with Large Pressure Gradient", arXiv:2307.04286v3 (2023) | https://arxiv.org/pdf/2307.04286 | 14156382, `d8b4778f9a9d4c6d...1cd628b1` | section II.C, p. 5, Eq. 17 and 18; reference [17] |

Full checksums of S2, S3 and S7 are in
`validation-data/manifest.json` and `validation-data/fetch_f054.py`.

### Sources that could not be read

- Westbrook and Dryer, "Simplified reaction mechanisms for the oxidation of hydrocarbon fuels in flames", Combust. Sci.
  Technol. 27 (1981) 31-43, doi:10.1080/00102208108946970: https://doi.org/10.1080/00102208108946970 answered HTTP 403
  (publisher, subscription); not read. No open copy was found by two web searches.
- Westbrook and Dryer (1984), Prog. Energy Combust. Sci. 10 (1984) 1-57, doi:10.1016/0360-1285(84)90118-7, the paper S9
  cites: https://doi.org/10.1016/0360-1285(84)90118-7 returned a 2663-byte redirect stub to the publisher; not read.
- An open secondary print of the 1981 table: https://www.osti.gov/biblio/5688510 (a search hit) is another report
  (Hair et al. 1991, catalytic coupling of methane; only its OSTI record page was read, its text not read), not the table;
  https://apps.dtic.mil/sti/pdfs/ADA445989.pdf answered HTTP 403;
  https://ntrs.nasa.gov/api/citations/20150020996/downloads/20150020996.pdf (Bittker 1993, 1112757 bytes) does not name
  Westbrook in its pp. 1-12 (text searched). curl failed (error 43) on osti.gov and janaf.nist.gov; Python urllib was used for those.
- `LongRecordsFlameD.zip` and `TUD_LDV_DEF.zip` of S1 were not downloaded: the brief asks for the scalar archive only.
- A downloadable public data set of a lifted methane jet flame: none found (see "Lift-off").

## Terms

- TNF (S1 to S3). S1 states no terms (the words terms, copyright, licence, permission, cite and redistribution do not
  occur in its text). S2, p. 2, "USE OF THE DATA": "Please contact R. Barlow if you use or publish these data and are
  not already on the TNF email distribution list. ... Averaged results and scatter plots of temperature and species mass
  fractions from these piloted flame experiments have already been widely published in modeling papers. No special
  permission is needed to include these data in further publications. However, ... we request that researchers contact
  us before presenting or publishing any further statistical analysis of the scatter data for these flames." S2, p. 2,
  "NOTICE": a US Government disclaimer of warranty and liability. No sentence grants redistribution of the files. S4
  (each archive page): "the workshop organizers cannot make any assurance of the accuracy of these data sets. Please read
  the documentation and referenced papers before using any of these data sets. Please also inform the data provider ...
  and R. Barlow if you have suggestions or find any problems". Use: allowed, publication of the averaged data allowed;
  redistribution of files: not granted. Nothing is vendored; the flame D numbers below are cited as the documentation
  allows publication of averaged results.
- NIST-JANAF (S7). janbanr.html (Credits): "Copyright 1986 by the U.S. Department of Commerce on behalf of the United
  States. All rights reserved. DISCLAIMER: NIST uses its best efforts ... NIST shall not be liable for any damage that may
  result from errors or omissions in the Database." No redistribution; nothing vendored; values cited.
- NASA/CR-2004-212887 (S5): no terms stated on the front-matter pages read (cover, STI page, title page, acknowledgments
  and the page "Available from ... Available electronically at http://gltrs.grc.nasa.gov"), which carry only a
  trade-name notice. Not a data set; cited only.
- GRI-Mech 3.0 (S6): as recorded in the manifest entry `gri-mech-30` (citation requested, no formal licence).
- S8: its p. 11437 states "Licensed under a CC-BY 4.0 license | Copyright (c) by the authors". S9: arXiv preprint; its
  licence was not read. Both are cited, not copied.

## Sandia flame D (S2, S3)

Burner and inflow (S2): main jet inner diameter d = 7.2 mm; pilot annulus inner diameter 7.7 mm (wall 0.25 mm), outer
diameter 18.2 mm; burner outer wall 18.9 mm (wall 0.35 mm); wind tunnel exit 30 cm by 30 cm (p. 3). Coflow 0.9 m/s
(+/- 0.05) at 291 K, 0.993 atm; main jet 25 % CH4, 75 % dry air by volume; jet kinematic viscosity 1.58e-05 m^2/s;
bulk velocity at 294 K, 0.993 atm: C 29.7, D 49.6, E 74.4, F 99.2 m/s (+/- 2) (p. 4). Pilot at the exit, flame D:
phi 0.77, T = 1880 K (+/- 50), rho = 0.180 kg/m^3, mass fractions N2 0.7342, O2 0.0540, H2O 0.0942, CO2 0.1098,
CO 4.07e-3, OH 0.0028 (p. 4). Pilot bulk velocity C 6.8, D 11.4, E 17.1, F 22.8 m/s (p. 5). Flame D Re = 22400 (p. 2);
Re of C to F 13400, 22400, 33600, 44800 (S1). Mixture fraction: Bilger form on C and H only, jet Y1H 0.0393, Y1C 0.1170,
coflow Y2H 0.0007, Y2C 0.0000, WTH 1.008, WTC 12.011 (p. 8); F_stoic = 0.351 (p. 9). Visible length about 67 d
(48 cm); L_stoic/d = 44.6, 47.0, 48.7, 47.5 for C, D, E, F; radiant fraction 0.064, 0.051, 0.041, 0.030 (p. 9).
Measurement stations: axial x/d = 5 to 80 (S1; S2 p. 9 says 5 to 75), radial x/d = 1, 2, 3, 7.5, 15, 30, 45, 60, 75 (p. 9).
File naming (p. 10): `DCL.Yfav` is flame D's centreline Favre average; `.Yave` ensemble (Reynolds) average.

Centreline, flame D. Files `pmCDEFarchives/pmD.stat/DCL.Yfav` (Favre) and `DCL.Yave` (Reynolds), header on line 4,
columns separated by spaces: 1 (labelled `r/d`, but holding x/d: the file is the axial profile), 2 `F`, 3 `Frms`,
4 `T(K)`, 5 `Trms`.

| x/d | F (Favre) | Frms | T K (Favre) | Trms K | F (Reynolds) | T K (Reynolds) |
|---|---|---|---|---|---|---|
| 5 | 0.9853 | 0.0318 | 298 | 4 | 0.9855 | 298 |
| 10 | 0.9652 | 0.0401 | 346 | 44 | 0.9626 | 352 |
| 15 | 0.9218 | 0.0536 | 474 | 117 | 0.9117 | 504 |
| 20 | 0.8480 | 0.0706 | 686 | 207 | 0.8297 | 749 |
| 25 | 0.7801 | 0.0803 | 940 | 255 | 0.7606 | 1009 |
| 30 | 0.6807 | 0.1167 | 1278 | 315 | 0.6549 | 1357 |
| 35 | 0.5878 | 0.1306 | 1572 | 306 | 0.5677 | 1630 |
| 40 | 0.4821 | 0.1204 | 1825 | 223 | 0.4762 | 1848 |
| 45 | 0.3904 | 0.1000 | 1945 | 151 | 0.3950 | 1957 |
| 50 | 0.3130 | 0.0859 | 1890 | 233 | 0.3237 | 1922 |
| 55 | 0.2603 | 0.0735 | 1764 | 283 | 0.2727 | 1813 |
| 60 | 0.2100 | 0.0672 | 1562 | 313 | 0.2241 | 1629 |
| 65 | 0.1793 | 0.0559 | 1412 | 280 | 0.1910 | 1471 |
| 70 | 0.1545 | 0.0466 | 1277 | 244 | 0.1637 | 1326 |
| 75 | 0.1340 | 0.0400 | 1170 | 217 | 0.1416 | 1212 |
| 80 | 0.1176 | 0.0344 | 1076 | 195 | 0.1240 | 1113 |

Radial, flame D, Favre averages. Files `pmD.stat/D15.Yfav`, `D30.Yfav`, `D45.Yfav`, the same columns (1 `r/d`, 2 `F`,
3 `Frms`, 4 `T(K)`, 5 `Trms`); negative r/d rows are the other side of the axis; D15 has two rows at r/d = 0.28.

| x/d = 15: r/d | F | T K | x/d = 30: r/d | F | T K | x/d = 45: r/d | F | T K |
|---|---|---|---|---|---|---|---|---|
| 0.00 | 0.9199 | 466 | 0.00 | 0.6817 | 1262 | 0.00 | 0.3806 | 1922 |
| 0.28 | 0.9011 | 541 | 0.42 | 0.6589 | 1325 | 0.56 | 0.3647 | 1911 |
| 0.56 | 0.8155 | 810 | 0.83 | 0.5763 | 1512 | 1.11 | 0.3248 | 1851 |
| 0.83 | 0.6638 | 1225 | 1.25 | 0.4577 | 1661 | 1.67 | 0.2755 | 1730 |
| 1.11 | 0.4170 | 1560 | 1.67 | 0.3071 | 1630 | 2.22 | 0.2181 | 1521 |
| 1.39 | 0.2209 | 1382 | 2.08 | 0.2067 | 1450 | 2.78 | 0.1683 | 1319 |
| 1.67 | 0.1073 | 954 | 2.50 | 0.1439 | 1184 | 3.33 | 0.1189 | 1061 |
| 1.94 | 0.0560 | 671 | 2.92 | 0.0933 | 907 | 3.89 | 0.0861 | 866 |
| 2.22 | 0.0290 | 497 | 3.33 | 0.0614 | 710 | 4.44 | 0.0640 | 735 |
| 2.50 | 0.0151 | 404 | 3.75 | 0.0440 | 603 | 5.56 | 0.0331 | 528 |
| 2.78 | 0.0047 | 329 | 4.17 | 0.0287 | 498 | 6.67 | 0.0136 | 395 |
| 3.06 | 0.0003 | 299 | 5.00 | 0.0089 | 362 | 7.78 | 0.0030 | 321 |
| | | | 5.83 | 0.0000 | 299 | | | |

## Lift-off (question 1 of ADR 1200)

S2 nowhere calls flames C to F lifted and states no lift-off height. It describes them as piloted flames "stabilized on a
burner" (p. 1), with the pilot flame stabilizer recessed "such that burnt gas is at the exit plane" (p. 4) and measured
pilot burnt gas at x/d = 1 (p. 4 and Fig. 2, p. 5); the photograph of flame D in Fig. 1 (p. 3, page image viewed) shows
the flame luminous from the burner exit. What S2 varies across C to F is local extinction (p. 2 to 3), not lift-off.
The Sandia piloted flames therefore carry no lift-off trend to compare with.

No lifted flame is listed on any TNF archive page (S4: simple jets, piloted jets, bluff body, swirl, hydrogen flames;
https://tnfworkshop.org/data-archives/lifted-flames/ answers 404). The one public lifted methane source read is S5: a
lifted CH4/air jet into a vitiated coflow of lean H2/air products (section 6.2.1, p. 124), jet d = 4.57 mm, 100 m/s,
Re 28,000, 320 K, mole fractions CH4 0.33, O2 0.15, N2 0.52 (Table 6.2, p. 125; the coflow column of the table is
misaligned in the text extraction and is not recorded), observed lift-off height H/d about 35 (p. 124; the
approximately sign is lost in extraction). Lift-off is "the lowest point where luminosity from the flame is detected"
(section 8.1, p. 173); its sensitivity to jet and coflow velocity is Fig. 8.2 (p. 175) and to coflow temperature Fig.
8.4 (p. 178), figures only, no tables, no data files. S5 is a NASA contractor report with no terms stated on the pages
read.

## One-step methane mechanism (Westbrook and Dryer)

The primary (1981) could not be read (above). The one open print read is S9, p. 5: the reaction
"CH4 + 2O2 + 7.52N2 -> CO2 + 2H2O + 7.52N2" (Eq. 17), the rate as A exp(-E/(R0 T)) times the concentrations of fuel
and oxidizer to the powers a and b (Eq. 18, symbols lost in text extraction), and "According to Westbrook and Dryer
[17], A = 1.3 x 10^9 s^-1, b = 0, E = 202.506 kJ/mol, a = -0.3, and b = 1.3 for methane" (the exponent letters are lost
in extraction; their order follows Eq. 18), with A raised to 2.8e9 and 1.3e10 in that paper's own cases. Its
reference [17] is Westbrook and Dryer (1984), not the 1981 paper. The printed unit s^-1 cannot be the unit of A for
orders summing to 1.0 with concentrations; the unit and the concentration units are not stated in S9 and stay
unresolved. Part 2 may use the exponents and E from S9 with that caveat, or treat A as a free scale (it does not enter
an adiabatic flame temperature).

## Thermodynamic data (S6, S7)

GRI-Mech 3.0 `berkeley-thermo30.dat`, NASA 7-coefficient blocks, T_mid 1000 K, first line of each block (the other
three are the coefficients, high range first):

| Species | Lines | Range in the file, K |
|---|---|---|
| O2 | 10 to 13 | 200, 3500 |
| H2O | 26 to 29 | 200, 3500 |
| CH4 | 58 to 61 | 200, 3500 |
| CO2 | 66 to 69 | 200, 3500 |
| N2 | 194 to 197 | 300, 5000 |

N2's low-range a6 is `-0.10208999E+04` (line 197, the sixth field). S8, p. 11438, changed it to -1021.07188 "to
enforce zero enthalpies at the reference temperature of 298.15 K" for its spreadsheet values.

NIST-JANAF, kJ/mol (units, T_r = 298.15 K and p = 0.1 MPa from the header of C-067.html), tab-separated .txt tables,
column 5 `H-H(Tr)` and column 6 `delta-f H`:

| Species, table | Line of 298.15 K | delta-f H at 298.15 K | H-H(Tr) at 2000 K | 2200 K | 2400 K | Lines |
|---|---|---|---|---|---|---|
| CH4, C-067 | 7 | -74.873 | 123.592 | 142.684 | 162.141 | 27, 29, 31 |
| O2, O-029 | 7 | 0 | 59.175 | 66.769 | 74.453 | 27, 29, 31 |
| N2, N-023 | 7 | 0 | 56.137 | 63.361 | 70.640 | 27, 29, 31 |
| CO2, C-095 | 6 | -393.522 | 91.439 | 103.562 | 115.779 | 24, 26, 28 |
| H2O(g), H-064 | 6 | -241.826 | 72.790 | 83.153 | 93.741 | 24, 26, 28 |

Arithmetic done here (not a source value): integrating the S6 polynomials with R = 8.314510 J/(mol K) (the value S8
p. 11439 gives for GRI-Mech 3.0) gives H(298.15) of CH4 -74.600, CO2 -393.510, H2O -241.826, N2 +0.001 kJ/mol, and
H(T) - H(298.15) within 0.07 % of JANAF for O2, N2 and CO2 at 2000 to 2400 K, 0.3 % to 0.6 % above it for H2O and 3.5 %
to 4.4 % above it for CH4 (a reactant, not present at those temperatures in complete combustion).

## Adiabatic flame temperature (S8)

Stoichiometric methane with air, reactants at 298.15 K, 1 atm (p. 11437, abstract). Air in the single-step case is
CEARUN's four-species air (N2 78.0840 %, O2 20.9476 %, Ar 0.9365 %, CO2 0.0319 % by mole, p. 11438) and, for the
GRI-Mech 3.0 benchmarks, N2/O2/Ar 78/21/1 % (p. 11439), the reaction written as
CH4 + 2 O2 + 7.42857 N2 + 0.09524 Ar -> CO2 + 2 H2O + 7.42857 N2 + 0.09524 Ar (Eq. 5, p. 11439, page image viewed).

| Case | Value | Place |
|---|---|---|
| Single-step complete combustion, CEARUN | 2326.35 K | Table III, p. 11441 |
| Single-step complete combustion, GRI-Mech 3.0 thermo (spreadsheet, N2 a6 changed as above) | 2330.55 K | Table III, p. 11441 |
| Chemical equilibrium, CEARUN | 2224.25 K | Table VII, p. 11442 |
| Chemical equilibrium, Cantera with GRI-Mech 3.0 | 2156.25 K | Table VII, p. 11442 |

The two complete-combustion values differ by 4.20 K (0.181 %, Table III); the equilibrium values by 68.00 K (3.057 %,
Table VII). The published band of the complete-combustion temperature of this mixture is therefore 2326.35 to 2330.55 K,
with the air as stated (it contains argon, so a part 2 calculation with 3.76 N2 per O2 differs from it by the argon
term).

## Open questions for the maintainer

1. Lift-off (ADR 1200 question 1). Found: the Sandia piloted flames carry no lift-off (S2, above); the TNF archive lists
   no lifted flame; the public lifted methane source read (S5) gives one lift-off height in text and the trends in
   figures only, with no data file. The maintainer's answer of 2026-12-16, relayed by the controller, splits the clause
   to its own item. Options for that item's reference: (a) S5, digitising Fig. 8.2 and 8.4, a NASA report with no terms
   stated; (b) a lifted-flame data set requested from its authors; (c) leave the new item without a reference until one
   with data files is found. Recommended: (a), with the digitising registered by that item, since S5 is a US Government
   report and the only open source found.
2. Data without a redistribution grant (ADR 1200 question 3). Found: S2 allows use and publication of averaged results
   ("No special permission is needed to include these data in further publications", p. 2) but grants no redistribution;
   NIST-JANAF states "All rights reserved". Done, as the maintainer's answer of 2026-12-16 says: no file or extract
   committed; manifest entries `f054-tnf-sandia-piloted-ch4-air` and `f054-nist-janaf-ch4-air-products` with URL,
   size, SHA-256 and the terms; `validation-data/fetch_f054.py` fetches and verifies. The entries have status
   `unresolved` with no `files`, because the existing test `crates/rcfd-io/tests/datapack.rs` (line 53) allows fetch
   URLs only from three hosts and an existing test is not edited (rule 2); this is the form of the F-971 precedent.
   Options: (a) keep this form; (b) add `tnfworkshop.org` and `janaf.nist.gov` to that test's host list (an edit of an
   existing test, the maintainer's word) so the entries can list `files` and `fetch.py` handles them. Recommended: (a).

## For part 2

Part 2 may cite these, each read here at the place given:

- T_ad, stoichiometric CH4-air, 298.15 K, 1 atm, complete combustion: 2326.35 K (CEARUN) and 2330.55 K (GRI-Mech 3.0
  thermo), Marzouk (2023) Table III, p. 11441; equilibrium 2224.25 K (CEARUN) and 2156.25 K (Cantera, GRI-Mech 3.0),
  Table VII, p. 11442; mixture of Eq. 5, p. 11439 (with argon).
- delta-f H at 298.15 K, kJ/mol: CH4 -74.873, CO2 -393.522, H2O(g) -241.826 (JANAF C-067 line 7, C-095 line 6,
  H-064 line 6, column 6).
- H(T) - H(298.15), kJ/mol, at 2000, 2200, 2400 K: CO2 91.439, 103.562, 115.779; H2O 72.790, 83.153, 93.741; N2 56.137,
  63.361, 70.640; O2 59.175, 66.769, 74.453 (JANAF column 5, lines in the table above).
- NASA-7 coefficients: `berkeley-thermo30.dat` lines above, read at run time from the file `fetch.py` fetches.
- One-step rate: E = 202.506 kJ/mol, orders -0.3 (CH4) and 1.3 (O2), A = 1.3e9 with an unresolved unit, from S9 p. 5
  (a secondary citing Westbrook and Dryer 1984, which was not read).
- For later items (F-1210, F-1211 of ADR 1200): flame D inflow and the centreline and radial values above, read at run
  time from `pmD.stat/*.Yfav` after `validation-data/fetch_f054.py`.

## What this record does not cover

No check, no limit, no code. The velocity archive and the long records of flame D were not read. The coflow column of
S5's Table 6.2 was not recorded. The Westbrook and Dryer primary was not read. Whether the arXiv licence of S9 allows
reuse was not read. `docs/validation-data.md` has a provenance section generated from the manifest; it is not mine to
regenerate and may now be not current.
