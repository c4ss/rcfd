---
type: source
tags: [adr-thread, multiphase, cavitation, validation, drift-flux]
sources: []
origin: docs/adr/ (ADR list below)
origin_commit: d9f1af34a
created: 2026-12-22
updated: 2026-12-22
status: draft
---

# ADR thread: a bubble column and a venturi against measurements (F-127)

**Origin:** the ADRs in the table below, `docs/adr/` at d9f1af34a.
**Kind:** ADR thread (one scoping record and registrations with result addenda), December 2026.
**How read:** the result sections, amendments and addenda were read in full, and the numbers here come from them; the designs were read by a script-made digest only. Most of the scoping record 1190 was read. ADR 1192 is ingested through its data section, [[doc-reference-data-f127-venturi-cavity]].

F-127 asks for two comparisons with measurements: the gas profile of a bubbly riser, and how the length of a sheet cavity in a venturi grows as the cavitation number falls. ADR 1190 chose the laminar VOF host with its drift-flux mixture and Schnerr-Sauer cavitation ([[cavitation-and-mass-transfer-models]]), and chose the sources. The first comparison was made and missed. The second has not been made, because the wedge-shaped mesh of the axisymmetric venturi diverged.

## Current state

- **F-127 is partial.** Clause 1 is compared and missed; clause 2 is not compared.
- **Riser (ADR 1191):** the profile has the measured M shape. Its values are too low and miss the band at all three heights. Three likely causes are named from what was observed, not proven: the bubbles slip along gravity only, the mixture has no turbulent dispersion, and the plume meanders. F-1222 (todo) adds turbulence and dispersion and runs the riser again.
- **Venturi wedge (ADRs 1193 to 1196):** the diagnosis went through three wrong suspects. Sliver cells, the pressure solver and the reconstruction are not the cause. The cause is the momentum diagonal, which the code averages over the three components: on a thin wedge one component is far larger than the others ([[component-diagonal]]). A single-phase run diverges in the same way.
- **The remedy is an opt-in**, `per_component_rau` (F-127, ADR 1196). With it the wedges of 2 and 10 degrees stay finite on the coarse mesh. The finer mesh still diverges.
- **An earlier opt-in**, `oblique_symmetry_flux` (ADR 1194), fixes the flux through symmetry planes that are not aligned with an axis. It does not make the thin wedge stable.

## ADRs

| ADR | Date | Kind | Item | Question | Outcome | Superseded by |
|---|---|---|---|---|---|---|
| [1190](../../docs/adr/1190-f127-bubble-column-and-sheet-cavity-scoping-record.md) | 2026-12-16 | scoping record | F-127 | Which host, which sources? | VOF host with mixture; Mandalahalli et al. 2023 (CC0) for the riser, Jahangir et al. 2018 for the venturi |  |
| [1191](../../docs/adr/1191-f127-registration-airlift-riser-gas-fraction-profile.md) | 2026-12-16 | registration, comparison | F-127, clause 1 | The gas profile of an airlift riser | partial: the shape met, the band missed | F-1222 (todo) |
| [1192](../../docs/adr/1192-f127-registration-venturi-sheet-length-trend.md) | 2026-12-16 | registration (reference data) | F-127, clause 2 | The sheet-cavity lengths of the venturi | partial: the wedge missed its uniform-flow check (V1), read later as a start-up transient (1193); no venturi run | 1193 |
| [1193](../../docs/adr/1193-f127-registration-wedge-diagnosis.md) | 2026-12-16 | diagnosis | F-127 | Why does the wedge diverge? | partial: slivers and the pressure solver excluded | 1194, 1195 |
| [1194](../../docs/adr/1194-f127-registration-oblique-symmetry-pressure.md) | 2026-12-16 | registration | F-127 | Fixed flux on oblique symmetry planes | partial: opt-in; the thin wedge still diverges | 1195 |
| [1195](../../docs/adr/1195-f127-registration-wedge-thin-angle.md) | 2026-12-17 | diagnosis | F-127 | The cause | done as a diagnosis: the component-averaged diagonal | 1196 |
| [1196](../../docs/adr/1196-f127-registration-per-component-rau.md) | 2026-12-17 | registration | F-127 | A diagonal per component | partial: opt-in; the finer mesh diverges |  |

## Key numbers and limits

- **ADR 1191:** root-mean-square differences of the gas fraction 0.02280, 0.01329 and 0.01828 against a band of 0.007144. Riser means 0.0259, 0.0250 and 0.0223 against 0.0368, 0.0323 and 0.0358 measured. The peaks are 0.0545 and 0.0414 with 0.0255 at the centre. The run took 14 000 steps and 250.1 minutes; an averaging window of at least 45 s is estimated to be needed. The band is this work's own choice (question 2, open).
- **ADR 1193:** the pipe flow on the 2-degree wedge is non-finite from step 14. A quarter pipe whose sides are turned by 45 degrees is non-finite from step 65, while the same quarter with its sides along the axes stays finite. The cost of a step lies in the re-linearisations of the cavitation source, at their cap of 180.
- **ADR 1194:** with the opt-in the turned quarter stays finite, and the 2-degree wedge is non-finite from step 16. The second step of the venturi probe takes 24.554 s.
- **ADR 1195:** the averaged diagonal is 1149 times the $x$ entry at 2 degrees, 47 times at 10 degrees and 6.3 times at 30 degrees. The single-phase host diverges at step 6.
- **ADR 1196:** Courant numbers 4.06e-2 and 4.08e-2 on the wedges of 2 and 10 degrees with 8 radial cells. With 16 cells the host stops: the Courant number of the phase fraction is 716.5, which needs more sub-steps than allowed. Mutation Q4 is not caught. The second step of the venturi probe takes 15.923 s.

## Open questions

- ADR 1191 question 2: the band of the riser comparison.
- Why the wedge with 16 radial cells diverges with the diagonal per component.

## Related

- [[doc-reference-data-f127-airlift-column]], [[doc-reference-data-f127-venturi-cavity]], [[adr-thread-vof-multiphase-particles]], [[cavitation-and-mass-transfer-models]], [[component-diagonal]], [[vof]], [[known-miss]]
- [[roadmap-multiphase-and-particles]]
- [[doc-reference-data]]
