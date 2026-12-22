---
type: source
tags: [reference-data, combustion]
sources: []
origin: docs/reference-data.md
origin_commit: d9f1af34a
created: 2026-12-22
updated: 2026-12-22
status: draft
---

# Reference data: F-054, F-129 Published flame references: Sandia flame D, NIST-JANAF, adiabatic flame temperature (ADR 1201)

**Origin:** [docs/reference-data.md](../../docs/reference-data.md), section "F-054, F-129 Published flame references: Sandia flame D, NIST-JANAF, adiabatic flame temperature (ADR 1201)" (lines 2790-2810) at d9f1af34a. The doc is generated from `docs/reference-data.d/*.part`.
**Kind:** repo doc section (reference-value audit record). Part of the hub [[doc-reference-data]].

## Summary

Published flame references: Sandia flame D, the NIST-JANAF tables, the adiabatic flame temperature. No check uses them yet.

## Key points

The section text follows verbatim so that every value, citation and verification label is quoted exactly. Headings are demoted and relative links rebased to the repo.

Recorded 2026-12-16 for ADR 1201 (a record: no check uses these values yet). Every value below was read that day from the file named, at the place named; files are fetched and verified by `validation-data/fetch_f054.py` (manifest datasets `f054-tnf-sandia-piloted-ch4-air`, `f054-nist-janaf-ch4-air-products`) or by `validation-data/fetch.py` (`gri-mech-30`). No copy of a source is kept in the repository: neither the TNF documentation nor NIST-JANAF grants redistribution (ADR 1201, "Terms"). Measured values are validation references; the adiabatic flame temperatures are computed references.

| Quantity | Source | Value and use |
|---|---|---|
| Sandia flame D, burner | Barlow and Frank, SandiaPilotDoc21.pdf (2007), p. 3 (read) | main jet inner diameter d = 7.2 mm; pilot annulus 7.7 mm inner, 18.2 mm outer; burner outer wall 18.9 mm; wind tunnel exit 30 cm by 30 cm |
| Sandia flame D, inflow | SandiaPilotDoc21.pdf, p. 4 and p. 5 (read) | jet 25 % CH4, 75 % dry air by volume; bulk velocity 49.6 m/s (+/- 2) at 294 K, 0.993 atm; jet kinematic viscosity 1.58e-05 m^2/s; coflow 0.9 m/s at 291 K; pilot burnt gas T = 1880 K (+/- 50), 11.4 m/s (p. 5), phi = 0.77 |
| Sandia flame D, mixture fraction | SandiaPilotDoc21.pdf, p. 8 and p. 9 (read) | Bilger form on C and H elements; F_stoic = 0.351; L_stoic/d = 47.0 (Favre mean, interpolated) |
| Sandia flame D, centreline Favre mean T | `pmCDEFarchives/pmD.stat/DCL.Yfav` of pmCDEF.zip, column 4 `T(K)` against column 1 (labelled `r/d`, holding x/d) (read) | peak 1945 K at x/d = 45; 1825 K at 40, 1890 K at 50 (the full axis in ADR 1201) |
| Sandia flame D, centreline Favre mean F | DCL.Yfav, column 2 `F` (read) | 0.3904 at x/d = 45, 0.4821 at 40, 0.3130 at 50 |
| Sandia flame D, radial profiles | `pmD.stat/D15.Yfav`, `D30.Yfav`, `D45.Yfav`, columns 1 `r/d`, 2 `F`, 4 `T(K)` (read) | the values in ADR 1201 |
| Methane-air adiabatic flame temperature, stoichiometric, 298.15 K, 1 atm | Marzouk (2023), ETASR 13(4) 11437-11444, doi:10.48084/etasr.6132, arXiv:2503.11826, Table III p. 11441 and Table VII p. 11442 (read) | single-step complete combustion 2326.35 K (CEARUN), 2330.55 K (GRI-Mech 3.0 thermo); chemical equilibrium 2224.25 K (CEARUN), 2156.25 K (Cantera GRI-Mech 3.0); air as in Eq. 5, p. 11439: CH4 + 2 O2 + 7.42857 N2 + 0.09524 Ar |
| Enthalpies of formation at 298.15 K, kJ/mol | NIST-JANAF tables C-067, C-095, H-064, column 6 `delta-f H`, row 298.15 (read) | CH4 -74.873, CO2 -393.522, H2O(g) -241.826; O2 and N2 0 |
| H(T) - H(298.15) at 2000, 2200, 2400 K, kJ/mol | NIST-JANAF, column 5 `H-H(Tr)` (read) | CO2 91.439, 103.562, 115.779; H2O 72.790, 83.153, 93.741; N2 56.137, 63.361, 70.640; O2 59.175, 66.769, 74.453; CH4 123.592, 142.684, 162.141 |
| One-step methane rate | Zhu, Liu and Sirignano, arXiv:2307.04286, p. 5, Eq. 18 (read), citing Westbrook and Dryer (1984), which was not read | A = 1.3e9 with the unit printed as s^-1, b = 0, E = 202.506 kJ/mol, orders -0.3 (CH4) and 1.3 (O2); a secondary print, units unresolved |
| Lift-off of a methane jet flame | Cabra, NASA/CR-2004-212887 (2004), section 6.2.1, Table 6.2, p. 124 to 125 (read) | lifted CH4/air jet into a vitiated coflow, H/d about 35 with d = 4.57 mm, jet 100 m/s, Re 28,000; lift-off against velocity in Fig. 8.2, p. 175 (a figure, no table) |

## Contradictions with the wiki

_None recorded at ingest. The text was copied by a script; the ADR it names was not read for this page._

## Pages this source informs

- [[doc-reference-data]] (hub)
- [[roadmap-heat-materials-and-chemistry]]
- [[doc-reference-data-wave18b-combustion]], [[doc-reference-data-wave28b-chemistry]], [[doc-reference-data-reactors-fwh]]
- [[adr-thread-combustion-references]]
