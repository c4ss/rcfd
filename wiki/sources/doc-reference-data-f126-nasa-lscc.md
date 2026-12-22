---
type: source
tags: [reference-data, fan-and-validation]
sources: []
origin: docs/reference-data.md
origin_commit: d9f1af34a
created: 2026-12-22
updated: 2026-12-22
status: draft
---

# Reference data: F-126 the NASA Low-Speed Centrifugal Compressor, the public compressor case (ADR 1106)

**Origin:** [docs/reference-data.md](../../docs/reference-data.md), section "F-126 the NASA Low-Speed Centrifugal Compressor, the public compressor case (ADR 1106)" (lines 2571-2593) at d9f1af34a. The doc is generated from `docs/reference-data.d/*.part`.
**Kind:** repo doc section (reference-value audit record). Part of the hub [[doc-reference-data]].

## Summary

The NASA Low-Speed Centrifugal Compressor chosen as the public compressor case: what its report states.

## Key points

The section text follows verbatim so that every value, citation and verification label is quoted exactly. Headings are demoted and relative links rebased to the repo.

Recorded 2026-12-16 for [ADR 1106](../../docs/adr/1106-f126-registration-public-compressor-case-nasa-lscc.md). The source was fetched that day and the pages named were read as images: M. D. Hathaway, R. M. Chriss, A. J. Strazisar, J. R. Wood, "Laser Anemometer Measurements of the Three-Dimensional Rotor Flow Field in the NASA Low-Speed Centrifugal Compressor", NASA Technical Paper 3527 (ARL-TR-333), June 1995, NTRS 19950025564 (https://ntrs.nasa.gov/citations/19950025564), a public NASA report. Printed page = PDF page less 4. The report is fetched by `validation-data/fetch.py --manifest validation-data/f126-lscc-manifest.json` and is not kept in the repository; its tables are under `validation-data/reference/f126_lscc_*.csv`. No run of the case exists yet: the limits are registered, not met.

| Quantity | Source | Value and use |
|---|---|---|
| Overall total pressure ratio (energy average at station 2 over the plenum), design flow 30.0 kg/s at 1862 rpm | Table VII, printed page 31 (read) | 1.141; row V1 of ADR 1106, limit 0.0016 |
| Impeller adiabatic efficiency, design flow, temperature based and torque based | Table VII, printed page 31 (read) | 0.922 and 0.922; the torque-based one is row V2 of ADR 1106, limit 0.0055 |
| Mass-averaged total temperature ratio, design flow | Table VII, printed page 31 (read) | 1.042; check C4 of ADR 1106 |
| The same four at 78.7 percent flow (23.6 kg/s) | Table VIII, printed page 32 (read) | 1.169, 0.907 (temperature based), 0.931 (torque based), 1.050; recorded, check C4 |
| Probe uncertainties: pressure, temperature, flow angle, mass flow | Table XIV, printed page 37 (read) | 0.0007 of the standard pressure (68.95 N/m2), 0.0019 (0.6 K), 1.5 degrees, 0.091 kg/s; the limit of V1 |
| Uncertainty bars of the efficiency, torque based and total-temperature based | Figure 17, printed page 44 (read from the image at 300 dpi, good to about 0.0007) | half-heights 0.005 and 0.020; the limit of V2 |
| Definitions of the averages and of the two efficiencies | Equation (1), printed page 6 (read); the exponent of the torque-based efficiency is printed as `gamma/(gamma-1)` and taken as `(gamma-1)/gamma` | `compare` of `crates/rcfd-io/tests/f126_lscc_reference.rs`, check C4 |
| 20 blades, backsweep 55 degrees, inlet diameter 0.870 m, inlet blade height 0.218 m, exit diameter 1.524 m, exit blade height 0.141 m, tip clearance 0.254 cm, standard day 288.2 K and 101 325 N/m2 | "Test Rotor", printed page 3; head of Table I, printed page 17; "Calculation Procedures", printed page 6 (read) | check C3 of ADR 1106 against the tables |
| Blade surface coordinates, 6 sections of 75 points | Table I, printed pages 17 to 22 (text layer, 30 rows read from the image) | `f126_lscc_blade_table1.csv` |
| Hub and casing flow path, 75 points | Table II, printed pages 23 and 24 (text layer, compared with the image) | `f126_lscc_flowpath_table2.csv` |
| Survey at station 2 at both flows, 22 points each | Tables VII and VIII, printed pages 31 and 32 (read) | `f126_lscc_station2_tables7_8.csv` |

## Contradictions with the wiki

_None recorded at ingest. The text was copied by a script; the ADR it names was not read for this page._

## Pages this source informs

- [[doc-reference-data]] (hub)
- [[validation-data-pack]], [[adr-thread-turbomachinery-interfaces-and-blade-passages]]
- [[f-126]], [[doc-validation-data]], [[doc-reference-data-wave29a-rotor-interfaces]]
