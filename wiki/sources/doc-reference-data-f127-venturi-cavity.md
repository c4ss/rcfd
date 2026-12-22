---
type: source
tags: [reference-data, multiphase, cavitation]
sources: []
origin: docs/reference-data.md
origin_commit: d9f1af34a
created: 2026-12-22
updated: 2026-12-22
status: draft
---

# Reference data: ADR 1192 (F-127): sheet-cavity length of an axisymmetric venturi against the cavitation number

**Origin:** [docs/reference-data.md](../../docs/reference-data.md), section "ADR 1192 (F-127): sheet-cavity length of an axisymmetric venturi against the cavitation number" (lines 2768-2788) at d9f1af34a. The doc is generated from `docs/reference-data.d/*.part`.
**Kind:** repo doc section (reference-value audit record). Part of the hub [[doc-reference-data]].

## Summary

Sheet-cavity length of an axisymmetric venturi against the cavitation number (Jahangir et al. 2018).

## Key points

The section text follows verbatim so that every value, citation and verification label is quoted exactly. Headings are demoted and relative links rebased to the repo.

Source, read: S. Jahangir, W. Hogendoorn, C. Poelma, "Dynamics of partial cavitation in an axisymmetric converging-diverging nozzle", Int. J. Multiphase Flow 106 (2018) 34-45, DOI 10.1016/j.ijmultiphaseflow.2018.04.019 (green open-access copy of the TU Delft repository; personal-use terms, so no part of the paper is kept here). Geometry from Fig. 1 (p. 36): throat diameter 16.6 mm, inlet and outlet 50 mm, half-angles 18 and 8 degrees, length 17 cm. Cavitation number Eq. 3 (p. 36-37) with the downstream pressure and the throat velocity.

Values read off Fig. 8 (p. 39), mean cavity length at detachment over the throat diameter, `l/d`, against `sigma`: the page rendered at 300 dpi, axes calibrated on the tick marks, markers located as connected components of their colour (resolution 0.04 in `l/d`, 0.0009 in `sigma`); only full markers (51 of 99 components) used. Bands of the full markers within 0.03 of each `sigma` used by [ADR 1192](../../docs/adr/1192-f127-registration-venturi-sheet-length-trend.md):

| sigma | full markers (sigma, l/d) | band of l/d |
|---|---|---|
| 0.40 | (0.402, 7.48), (0.429, 6.00) | 6.00 to 7.48 |
| 0.55 | (0.536, 4.44), (0.537, 4.26), (0.540, 4.46) | 4.26 to 4.46 |
| 0.70 | (0.677, 2.67), (0.684, 2.86), (0.703, 2.61), (0.719, 2.22), (0.724, 2.69) | 2.22 to 2.86 |
| 0.90 | (0.870, 1.67), (0.877, 1.42), (0.894, 1.44), (0.907, 1.33), (0.921, 1.39) | 1.33 to 1.67 |

The paper's own error of a cavity length from the finite frame rate is below 4 % (section 3.1, p. 37).

## Contradictions with the wiki

_None recorded at ingest. The text was copied by a script; the ADR it names was not read for this page._

## Pages this source informs

- [[doc-reference-data]] (hub)
- [[cavitation-and-mass-transfer-models]]
- [[doc-reference-data-f127-airlift-column]], [[doc-reference-data-wave29b-cavitation]], [[adr-thread-vof-multiphase-particles]]
- [[doc-case-schema-multiphase-mixture-cavitation]]
- [[adr-thread-bubble-column-and-venturi]]
