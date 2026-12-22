---
type: source
tags: [adr-thread, combustion, flamelet, reference-data]
sources: []
origin: docs/adr/ (ADR list below)
origin_commit: d9f1af34a
created: 2026-12-22
updated: 2026-12-22
status: draft
---

# ADR thread: flame references, a one-step mechanism and a flamelet table (F-054, F-129)

**Origin:** the ADRs in the table below, `docs/adr/` at d9f1af34a.
**Kind:** ADR thread (one scoping record, one record of references and two registrations), December 2026.
**How read:** the result sections, amendments and addenda were read in full, and the numbers here come from them; the designs were read by a script-made digest only. Of ADR 1201 the first part was read by digest, the rest in full.

F-054 and F-129 ask for the temperature of a methane jet flame against a published benchmark. ADR 1200 found that the comparison cannot be made yet: species and heat release exist only in the constant-density solver, and a jet flame needs variable density with turbulence. So the thread did the parts that can be done without it.

## Current state

- **F-054 and F-129 are partial.** No jet flame has been computed.
- **The references are recorded** (ADR 1201, [[doc-reference-data-f054-flame-references]]): the inflow and profiles of Sandia flame D, and adiabatic flame temperatures. No measured data of the TNF workshop is committed; a script fetches it and a manifest names it (answer of 2026-12-16). The Sandia flames do not lift off, so lift-off became an item of its own.
- **A one-step methane mechanism** reaches the published temperature of complete combustion in a closed reactor without flow (ADR 1202). The original paper, Westbrook and Dryer 1981, was not read: the constants are from a secondary source, and the unit of the rate factor is unresolved. The reader accepts the `FORD` keyword for reaction orders.
- **A flamelet table has a file format of its own**, `docs/flamelet-table-format.md`, read by `flamelet_file.rs` (ADR 1203). No GRI table was built, and the libraries are not connected to a case.

> [!warning] Contradiction
> The gap of F-054 in `docs/roadmap.json` (d9f1af34a) says that ADR 1200's variable-density work is "F-1209 to F-1211". These were the numbers the ADR proposed. In the roadmap today F-1209 is sliding about a turned axis, F-1210 a fan rotor demonstration and F-1211 a solid speed history.

## ADRs

| ADR | Date | Kind | Item | Question | Outcome | Superseded by |
|---|---|---|---|---|---|---|
| [1200](../../docs/adr/1200-f054-f129-combustion-scoping-record.md) | 2026-12-16 | scoping record, answers | F-054, F-129 | What stands between rcfd and a jet flame? | variable-density RANS with species is missing; answers of 2026-12-16 |  |
| [1201](../../docs/adr/1201-f054-f129-record-published-flame-references.md) | 2026-12-16 | record of references | F-054, F-129 | Flame D, thermodynamic tables, flame temperatures | recorded; one source not read |  |
| [1202](../../docs/adr/1202-f054-registration-one-step-methane-flame-temperature.md) | 2026-12-16 | registration | F-054 | One-step methane in a closed reactor | partial: only the case without flow |  |
| [1203](../../docs/adr/1203-f129-registration-a-documented-flamelet-table-file.md) | 2026-12-16 | registration | F-129 | A file format for flamelet tables | partial: no flame compared |  |

## Key numbers and limits

- **ADR 1201:** published adiabatic temperature of complete combustion 2326.35 K (CEARUN) and 2330.55 K (from the GRI thermodynamic data); equilibrium 2224.25 K and 2156.25 K. The rate exponents are -0.3 and 1.3, the activation energy 202.506 kJ/mol.
- **ADR 1202:** end temperature 2330.572 K, 0.0220 K from 2330.55 K (limit 4.20 K); 6 of 6 mutations caught. The checks that need the fetched data are skipped in the gate.
- **ADR 1203:** 12 of 12 wrong files refused; mutations M1 to M7 caught.

## Open questions

- The unit of the rate factor in the one-step mechanism (ADR 1201).

## Related

- [[doc-reference-data-f054-flame-references]], [[doc-reference-data-wave18b-combustion]], [[doc-reference-data-wave28b-chemistry]], [[doc-case-schema-chemistry]], [[chemical-kinetics-arrhenius]], [[rcfd-reactor]]
- [[adr-thread-engine-milestone]] (stage 7 needs the same solver), [[roadmap-heat-materials-and-chemistry]]
- [[adr-thread-early-physics-models]] (reactions and variable density as they were first built), [[doc-reference-data]]
