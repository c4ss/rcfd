---
type: source
tags: [adr-thread, structural, fem, case-file, materials]
sources: [doc-solid-case-file, doc-roadmap-json]
origin: docs/adr/ (ADR list below)
origin_commit: d9f1af34a
created: 2026-12-22
updated: 2026-12-22
status: draft
---

# ADR thread: the solid case file, its analyses and materials (December 2026)

**Origin:** the ADRs in the table below, `docs/adr/` at d9f1af34a; statuses from `docs/roadmap.json`.
**Kind:** ADR thread (registrations with result addenda), 2026-11-29 to 2026-12-21.
**How read:** 1270, 1271 and 1278 were read in full, and `docs/solid-case-file.md`, from which the keys are described, was read in full. All other ADRs of the table were read by a script-made digest only (opening, design start, decision lines, result notes, each cut to a length); for them only outcomes are given.

How the [[solid-case-file]] grew from two analyses (static and modal) to nearly all that the library [[rcfd-fem]] can do. The regions, meshes and shell sections of the same file are on [[adr-thread-solid-case-regions-and-shells]], the first version and the entry points on [[adr-thread-structural-case-file-and-fan-blade]].

## Current state

- **One pattern in every record:** a new table is off unless written; a file run equals the library run in bits; bad keys are refused with key and line; the existing case files keep their outputs. At most one analysis per case.
- **Linear analyses:** buckling, pre-stressed modes, rotating modes with a Campbell table, cyclic modes, harmonic response, linear transient (F-403 done, ADRs 0863 and 0866); the direct harmonic solve and the radiated sound (F-435 done, ADR 0869); quasi-static time stepping, fatigue, the Coriolis option and random vibration (F-435, ADR 0872); the split Campbell table of a cyclic sector, `rotating.campbell = "split"` (F-1016 done, ADR 0920).
- **Materials:** hyperelastic with the B-bar formulation (F-621 done, ADR 0864), orthotropic with fixed axes (ADR 0869), viscoelastic and creep (ADR 0872), creep with an Arrhenius factor (F-1014 done, ADR 0923), the elastic material with `formulation = "bbar"` (F-1010 done, ADR 1071).
- **Nonlinear:** a static analysis with load steps and the incompatible-mode Hex8 (F-973 done, ADRs 0867 and 0870); a transient study with the energy-momentum step (F-1142 done, ADR 1002), whose report `rcfd solid` and `solid_run` return (F-1144 done, ADR 1016); the Cauchy stress at finite strain (F-1011 done, ADR 1256); the inertia and the retry of each increment (F-842 done, ADR 1270).
- **Results:** fatigue fields in the `.vtu` (F-533 done, ADR 1271); the random response with tables, patterns and correlation (F-565 done, ADR 1278).
- **Before the solve:** free rigid-body motions of a model are found, and `analysis.free_free = true` declares them as meant (F-1080 done, ADR 1084).
- **Not in the file yet** ([[doc-solid-case-file]]): temperatures and load histories, the shift function of a Prony material, cylindrical material axes, fatigue from a counted or a spectral history (F-605 todo), complex cross-spectra.

## ADRs

| ADR | Date | Kind | Item | Question | Outcome | Superseded by |
|---|---|---|---|---|---|---|
| [0863](../../docs/adr/0863-f403-registration-solid-case-buckling-prestress-rotating.md) | 2026-11-29 | registration | F-403 | Buckling, pre-stressed and rotating modes in the file | done for its part | 0866 |
| [0864](../../docs/adr/0864-f621-registration-case-file-key-for-hyperelastic-materials.md) | 2026-11-29 | registration | F-621 | The hyperelastic material and the block formulation | proposed partial, recorded done: the one miss was the test's set-up |  |
| [0866](../../docs/adr/0866-f403-registration-solid-case-cyclic-harmonic-transient.md) | 2026-11-29 | registration, part 2 | F-403 | Cyclic modes, harmonic response, transient, supports and constraints | done |  |
| [0867](../../docs/adr/0867-f973-registration-solid-case-nonlinear-static-analysis.md) | 2026-11-29 | registration | F-973 | A nonlinear static analysis with load steps | partial: one mutation of the two tolerances not caught | 0870 |
| [0869](../../docs/adr/0869-f435-registration-solid-case-orthotropic-direct-harmonic-sound.md) | 2026-11-29 | registration, part 1 | F-435 | Orthotropic materials, direct harmonic solve, radiated sound | partial for part 1 | 0872 |
| [0870](../../docs/adr/0870-f973-registration-newton-tolerances-told-apart.md) | 2026-11-29 | registration | F-973 | A check that tells the two Newton tolerances apart | done |  |
| [0872](../../docs/adr/0872-f435-registration-solid-case-viscoelastic-creep-fatigue-random.md) | 2026-11-29 | registration, part 2 | F-435 | Viscoelastic and creep materials, fatigue, Coriolis, random vibration | proposed partial, recorded done: the late row was the test's set-up |  |
| [0920](../../docs/adr/0920-f1016-registration-case-file-key-split-campbell.md) | 2026-11-30 | registration | F-1016 | The key of the split Campbell table | done; the key stays outside the schema |  |
| [0922](../../docs/adr/0922-f1014-registration-arrhenius-creep-case-key.md) | 2026-11-30 | registration | F-1014 | The key of Arrhenius creep, in the schema | done by its rule, but not merged so: it changed a schema digest | 0923 |
| [0923](../../docs/adr/0923-f1014-registration-adr-0922-checks-with-the-keys-outside-the-schema.md) | 2026-11-30 | registration, repeat | F-1014 | The same with both keys read outside the schema | done |  |
| [1002](../../docs/adr/1002-f1142-registration-solid-case-nonlinear-transient-study-and-energy-momentum-step.md) | 2026-12-05 | registration | F-1142 | The nonlinear transient study and its energy-momentum step | done |  |
| [1010](../../docs/adr/1010-f1010-registration-elastic-material-takes-the-bbar-formulation.md) | 2026-12-05 | registration | F-1010 | The elastic material takes the B-bar formulation | stopped at an existing test that refuses it | 1066 |
| [1011](../../docs/adr/1011-f1011-registration-cauchy-stress-in-the-nonlinear-static-output.md) | 2026-12-05 | registration | F-1011 | The stress at finite strain in the report and the `.vtu` | landed by ADR 1256 | 1256 |
| [1016](../../docs/adr/1016-f1144-registration-nonlinear-transient-report-in-rcfd-solid-and-solid-run.md) | 2026-12-05 | registration | F-1144 | The transient study in `rcfd solid` and `solid_run` | done |  |
| [1066](../../docs/adr/1066-f1010-registration-elastic-bbar-key-without-rf-17.md) | 2026-12-05 | registration | F-1010 | The same without the refusing row | partial: a file-list check missed as worded | 1071 |
| [1071](../../docs/adr/1071-f1010-registration-d1-from-the-registration-and-rf-17-removed.md) | 2026-12-05 | registration, repeat | F-1010 | That check again, the refusing row removed on the maintainer's answer | done |  |
| [1084](../../docs/adr/1084-f1080-registration-solid-rigid-modes-diagnostic.md) | 2026-12-05 | registration | F-1080 | Free rigid-body motions found before the solve | done (roadmap) |  |
| [1256](../../docs/adr/1256-f1011-registration-landing-the-cauchy-stress-of-the-nonlinear-static-output.md) | 2026-12-21 | registration, landing | F-1011 | The Cauchy stress of ADR 1011 on today's main | proposed partial; done in the roadmap |  |
| [1270](../../docs/adr/1270-f842-registration-inertia-and-retry-in-the-nonlinear-report.md) | 2026-12-21 | registration | F-842 | Inertia and retry of every accepted increment | done; Q1 open |  |
| [1271](../../docs/adr/1271-f533-registration-fatigue-fields-of-the-solid-case-file.md) | 2026-12-21 | registration | F-533 | Fatigue life, damage rate and safety factor as fields | done |  |
| [1278](../../docs/adr/1278-f565-registration-random-response-in-the-case-file.md) | 2026-12-22 | registration | F-565 | Random response from tables, patterns and a correlation | proposed partial, done by the lead's note (R8 met after amendment 2) |  |

## Key numbers and limits

From the three ADRs read in full:

- **Inertia and retry** (ADR 1270): `nonlinear.indefinite_retry` switches the retry on; the report gives `inertia` and `retried` for each increment and a warning where the inertia is above 0, that is, where the equilibrium is not shown to be stable. The column case reports 0, 2, 2, 2. The $16^3$ punch block ends with inertia 1 at full load and retries at increments 8 and 10; its pressure ratio is within 1.2e-8 of the reference (limit 3e-8) and its centre displacement within 1.8e-8 (limit 1.6e-7). Six of six mutations caught.
- **Fatigue fields** (ADR 1271): `fatigue.fields` writes `life`, `damage_rate` and `safety_factor`. On 4275 nodes they equal the library in bits. Life is 0.755 and the safety factor 0.988 of the hand values. An infinite life is written `inf`; a refusal names the point and the line.
- **Random response** (ADR 1278): `random_vibration.table`, `stress_table`, `patterns` and `correlation`, and `[analysis] type = "random"`. None of 5740 numbers differs from the library for force, base and correlated excitation, also through `rcfd solid`. Eight of eight mutations caught.

> [!note] Partial in the ADR, done in the roadmap
> Several records propose partial because one row was met only after a correction of its own test. The lead recorded those items done where the corrected row is an active test and every other row held (F-621, F-435, F-565, F-1011). The roadmap's word is used on this page.

## Open questions

- **Keys outside the schema** (ADR 0920 Q1, ADR 1270 Q1): many later keys are read from the raw file and are in no schema listing, because a new schema field changes a recorded digest. ADR 1270 asks to make `indefinite_retry` a field. The list is on [[doc-solid-case-file]].
- **A lost output list** (ADR 1278): the `random_vibration` report loses its list of outputs, because the map of written files is stored under the same key `outputs`. Recommendation (a): a key of its own, `response`. Corrected in the batch that lands next (decision 13, ADR 1306, commit f264d550c).
- F-605, the broadband fatigue life of a stress component, and F-625, the warping unknown of Beam2, have no case key yet.

## Related

- [[solid-case-file]], [[doc-solid-case-file]], [[structural-solver]], [[rcfd-fem]], [[roadmap-structural-solver]]
- [[adr-thread-solid-case-regions-and-shells]], [[adr-thread-structural-case-file-and-fan-blade]]
- Library side: [[adr-thread-structural-dynamics-harmonic]], [[adr-thread-structural-rotordynamics]], [[adr-thread-structural-materials-nonlinear]], [[adr-thread-structural-hyperelastic-and-follower]], [[adr-thread-structural-incompatible-hex8-rule-l]], [[adr-thread-structural-creep-and-temperature]], [[adr-thread-structural-fatigue-and-radiated-sound]]
- The first plans and elements: [[adr-thread-structural-plan]], [[adr-thread-structural-basic-tier]], [[adr-thread-structural-verification-elements]]
- [[adr-thread-validate-case-diagnostics]], [[adr-thread-solved-motion-and-connectors]] (a rotor's inertia taken from a solid case)
- Concepts: [[harmonic-and-random-response]], [[fatigue]], [[campbell-diagram]], [[hyperelastic-materials]]
