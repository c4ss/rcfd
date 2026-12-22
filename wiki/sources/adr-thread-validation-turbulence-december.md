---
type: source
tags: [adr-thread, turbulence, validation, les, flat-plate, naca0012, viscosity]
sources: [doc-reference-data-f043-naca0012-sst, doc-reference-data-f041-tmr-sa-flat-plate, doc-reference-data-f111-kadoya-air, doc-reference-data-f207-decaying-grid-turbulence, doc-reference-data-f125-naca0012-rough-pipe]
origin: docs/adr/ (ADR list below)
origin_commit: d9f1af34a
created: 2026-12-22
updated: 2026-12-22
status: draft
---

# ADR thread: turbulence and validation work of December 2026 (F-041, F-043, F-111, F-125, F-207, F-221, F-269, F-966, F-967, F-970, F-1145)

**Origin:** the ADRs in the table below, `docs/adr/` at d9f1af34a.
**Kind:** ADR thread (registrations, diagnoses and one scoping record), 2026-12-05 to 2026-12-16.
**How read:** ADRs 1024, 1125, 1166, 1167, 1182 and 1184 in full; the others by digest (title, status, roadmap note, answers), for which only outcomes are given.

These ADRs take open validation gaps one by one. Most do not close their item. They say how large the miss is, and whether it belongs to the code, to the model or to the correlation used as reference.

## Current state

- **Wall force of second order (F-966, done, ADR 1024; F-1145, done).** `rcfd_post::integrals::wall_force_and_moment_second_order` is an option; the standard integral is unchanged. A force report takes it with `component = "total_second_order"`. The Richardson values of both integrals agree closely, so the standard one is a coarse-mesh error of about 1 %, not a wrong limit.
- **Spalart-Allmaras with `relax_nut = 1.0` (F-967, done).** On the flat plate it gives the default's result. At 13 and 16 degrees of the NACA 0012 the residuals stall because the eddy viscosity of one near-wall cell alternates between two values; a relaxation of 0.5 removes it. No default changed.
- **Laminar plate against Blasius (F-970, partial).** Every physical check holds in a test of the gate; the time limit was missed on a loaded machine.
- **Spalart-Allmaras on the flat plate (F-041, partial).** The miss against the power law comes from the missing symmetry segment upstream of the plate: with it the difference is inside 5 %. The maintainer restated the acceptance on 2026-12-16: the power law and the TMR reference within 5 %, White's formula reported only. What is missing is a sequence of three nested meshes that all converge.
- **SST on the aerofoil (F-043, partial).** Lift at 0, 4 and 8 degrees is within the scatter of Ladson's data. The lift slope is 2.76 % over McCroskey's formula against a limit of 2 %. A wall-resolved aerofoil and angles above 8 degrees are not done. The log-law slope of SST is a property of the published equations and not a defect (ADR 1124). The Wilcox model with a low-Reynolds option exists in the library only (ADR 1126).
- **Viscosity of air (F-111, partial).** The miss of Sutherland's law at 400 and 500 K belongs to the law. `rcfd_core::fluids::air_viscosity_kadoya` is an option; the default is unchanged.
- **LES (F-207, partial)** is split into parts (ADR 1180). Synthetic inflow is met. Decaying turbulence misses its limits. The channel is ready, and its long run has not been made.
- **Reference data (F-125, partial):** McCroskey's correlations and Nikuradse's rough pipes were read from open copies; AGARD AR-138, Armaly's lengths and the tube table were not obtained.
- **Wet steam (F-221, partial):** the two mutations that had survived are caught at library level.
- **Data-gated tests (F-269, partial):** `RCFD_DATA_REQUIRE=1` turns a skip for missing data into a failure; it is off by default and the gate does not set it.

> [!warning] Contradiction: ADR 1182 on the number of missed points
> The result table and its addendum count 2 of 10 spectrum points outside 20 %. The gap text for the roadmap, and with it `docs/roadmap.json` (F-207), says one of ten. The table's values show two: +0.2226 and -0.2395.

## ADRs

| ADR | Date | Kind | Item | Question | Outcome | Superseded by |
|---|---|---|---|---|---|---|
| [1023](../../docs/adr/1023-f970-registration-blasius-plate-checks-in-the-gate.md) | 2026-12-05 | registration | F-970 | Blasius plate in a test the gate runs | partial: only the time row missed |  |
| [1024](../../docs/adr/1024-f966-registration-second-order-wall-force-integral.md) | 2026-12-05 | registration | F-966 | A second-order wall force integral as an option | done |  |
| [1027](../../docs/adr/1027-f967-registration-sa-relax-nut-on-the-flat-plate-and-the-stalled-residuals.md) | 2026-12-05 | registration | F-967 | `relax_nut = 1.0` on the plate, and the stalled residuals | partial by a lint of its run | [1045](../../docs/adr/1045-f967-registration-adr-1027-checks-run-a-fourth-time-unamended.md) |
| [1034](../../docs/adr/1034-f967-registration-adr-1027-checks-run-again-unamended.md) | 2026-12-05 | registration (re-run) | F-967 | The checks of 1027 unamended | partial: one mutation did not run | [1045](../../docs/adr/1045-f967-registration-adr-1027-checks-run-a-fourth-time-unamended.md) |
| [1039](../../docs/adr/1039-f967-registration-adr-1027-checks-run-a-third-time-unamended.md) | 2026-12-05 | registration (re-run) | F-967 | The same, a third time | partial: the same mutation did not run | [1045](../../docs/adr/1045-f967-registration-adr-1027-checks-run-a-fourth-time-unamended.md) |
| [1045](../../docs/adr/1045-f967-registration-adr-1027-checks-run-a-fourth-time-unamended.md) | 2026-12-05 | registration (re-run) | F-967 | The same, a fourth time | done |  |
| [1044](../../docs/adr/1044-f1145-registration-second-order-wall-force-report-component.md) | 2026-12-05 | registration | F-1145 | The second-order force as a component of force reports | partial | [1047](../../docs/adr/1047-f1145-registration-adr-1044-checks-run-again-with-e1-iii-at-load.md) |
| [1047](../../docs/adr/1047-f1145-registration-adr-1044-checks-run-again-with-e1-iii-at-load.md) | 2026-12-05 | registration (re-run) | F-1145 | The checks of 1044 with one row at load | done |  |
| [1110](../../docs/adr/1110-f125-registration-open-data-for-naca0012-pipe-friction-step-and-tube.md) | 2026-12-16 | registration | F-125 | Open data for aerofoil, pipe, step and tube | partial |  |
| [1124](../../docs/adr/1124-f043-registration-sst-log-law-slope-from-the-published-equations.md) | 2026-12-16 | registration | F-043 | The log-law slope of SST from the published equations | no defect; item partial |  |
| [1125](../../docs/adr/1125-f043-registration-naca0012-sst-and-bsl-against-ladson-mccroskey-and-tmr.md) | 2026-12-16 | registration | F-043 | NACA 0012 with SST and BSL | partial: the lift slope is a known miss |  |
| [1126](../../docs/adr/1126-f043-registration-wilcox-k-omega-low-re-toggle.md) | 2026-12-16 | registration (two) | F-043 | Wilcox k-omega with a low-Reynolds option | library part done; item partial |  |
| [1159](../../docs/adr/1159-f221-registration-the-surviving-mutations-on-the-current-head.md) | 2026-12-16 | registration | F-221 | The surviving mutations of wet steam | caught; item partial |  |
| [1162](../../docs/adr/1162-f269-registration-data-gated-fail-switch-and-inline-scan.md) | 2026-12-16 | registration | F-269 | A switch that fails data-gated tests; a scan of inline tests | part done |  |
| [1166](../../docs/adr/1166-f111-registration-the-sutherland-air-viscosity-miss-and-an-opt-in-kadoya-law.md) | 2026-12-16 | registration | F-111 | Sutherland's miss, and an optional Kadoya law | partial: the maintainer's word is open |  |
| [1167](../../docs/adr/1167-f041-registration-sa-flat-plate-mesh-study-and-deviations.md) | 2026-12-16 | registration | F-041 | Mesh study of the SA plate | partial |  |
| [1180](../../docs/adr/1180-f207-les-catalogue-scoping-record.md) | 2026-12-16 | scoping record | F-207 | LES acceptance in parts | P1 to P3 registered as 1181 to 1183 |  |
| [1181](../../docs/adr/1181-f207-registration-random-fourier-mode-inflow.md) | 2026-12-16 | registration | F-207 | Synthetic inflow from random Fourier modes | clause met; item partial |  |
| [1182](../../docs/adr/1182-f207-registration-decaying-isotropic-turbulence-against-comte-bellot-corrsin.md) | 2026-12-16 | registration | F-207 | Decaying turbulence against Comte-Bellot and Corrsin | partial: spectrum and energy missed |  |
| [1183](../../docs/adr/1183-f207-registration-inflow-outflow-channel-les.md) | 2026-12-16 | registration | F-207 | Channel LES with inflow and outflow | registered; the heavy check H1 not run |  |
| [1184](../../docs/adr/1184-f207-diagnosis-channel-les-step-time.md) | 2026-12-17 | diagnosis | F-207 | The time of a channel step | diagnosed; one change recommended |  |

## Key numbers and limits

- **ADR 1024.** On a linear field the integral is exact to 2.8e-13. Mean drag of the cylinder at Re 100 on three meshes: 1.33528, 1.34223, 1.34586 (observed order 1.777) against 1.32259, 1.33285, 1.33900 with the standard integral (order 1.387). Richardson values: 1.35014 and 1.34901. All four mutations were caught.
- **ADR 1125.** Mesh M1w-far500, 32 768 cells, $y^+$ about 40. The lift of SST differs from Ladson's by 0.0072, 0.0096 and 0.0039 at 0, 4 and 8 degrees (limit 0.018), of BSL by 0.0115 at 4 degrees. $c_{d0}$ is 0.0083202, 2.8 % over the TMR CFL3D value. The slope is 0.109208 per degree.
- **ADR 1166.** Sutherland against Kadoya: -1.06 % at 400 K and -1.59 % at 500 K. The Kadoya option against Huber: +0.372 %, -0.019 % and +0.128 % at 300, 400 and 500 K. It is valid from 85 to 2000 K.
- **ADR 1167.** With the upstream symmetry segment the difference from the power law at $x = 1.0$ goes from +5.29 % to +3.61 %. On the finest nested TMR grid $C_f$ is 0.85 % over CFL3D on the same grid. The Richardson value is 3.17 % over the reference. The 816-cell grid ends in a limit cycle. White's formula lies 8.5 % above the power law, and CFL3D itself is 5.88 % under it.
- **ADR 1182.** $32^3$ cells, PISO, Smagorinsky constant 0.17. The spectrum misses by +22.3 % at station 98 and -24.0 % at station 171 (limit 20 %). The resolved energy is +14.9 % at 98 (limit 13 %) and -0.06 % at 171. Without a model the energy at $k$ 1.0 and 1.5 per cm is 2.16 and 5.96 times the measured one, as predicted.
- **ADR 1184.** A step on 262 144 cells takes 3.586 s, so H1 is about 3.0 h; the 42 s of ADR 1183's probe were a loaded machine. The two pressure solves take 83.7 % of the step, and the multigrid built anew for each solve 37.8 %. Four threads give a factor of 1.006. Building the matrix and the multigrid once per step would bring the step to 0.73 to 0.79 of its time with the same bits.

## Open questions

- F-043: the two questions of ADR 1125, option (a) recommended for both.
- F-111: whether the optional law meets the clause while the default misses it (ADR 1166, question 1). The lead took option (a) on the standing instruction; the roadmap still asks for the maintainer's word.
- F-269: whether the gate fetches the data and sets the switch (ADR 1162, question 1).
- F-207: the run of H1. ADR 1184 also notes that the WALE constant 0.325 used there is not in Nicoud and Ducros (1999), who set 0.5 ([[doc-reference-data-f207-wale-constant]]).

## Related

- [[flat-plate]], [[naca0012]], [[cylinder-re100]], [[spalart-allmaras]], [[k-omega-sst]], [[k-omega-wilcox]], [[les-and-des]], [[viscosity]], [[blasius-solution]], [[validation-data-pack]], [[rcfd-post]], [[rcfd-turb]], [[gci-richardson]], [[adr-thread-early-turbulence]], [[adr-thread-simulation-milestones-validation]], [[adr-thread-wet-steam]], [[doc-reference-data-f207-channel-les]], [[doc-reference-data-f207-synthetic-inflow]], [[roadmap-turbulence]]
