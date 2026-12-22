---
type: source
tags: [adr-thread, fan, turbomachinery, mixing-plane, frozen-rotor, mesh, structural]
sources: []
origin: docs/adr/ (ADR list below)
origin_commit: d9f1af34a
created: 2026-12-22
updated: 2026-12-22
status: draft
---

# ADR thread: turbomachinery interfaces, blade passages and the fan rotor's structure

**Origin:** the ADRs in the table below, `docs/adr/` at d9f1af34a, and the status of their items in `docs/roadmap.json`.
**Kind:** ADR thread (registrations with result addenda), 9 ADRs, 2026-11-29 to 2026-12-17.
**How read:** no ADR of this page was read in full. All 9 were read by a script-made digest only (its opening, the start of its design, its decision lines, result addenda and lead notes, each cut to a length), so a detail missing here may still be in the ADR.

The fan work since 2026-11-25 apart from the FAN-01 design point itself, which is on [[adr-thread-fan01-design-point]]. It has three parts: the steady and transient rotor-stator interfaces (F-126), meshes of published blade passages (F-133, F-1193), and the blade as a solid (F-593, F-406, F-971). None of it predicts a measured fan or compressor yet.

## Current state

- **A public validation case is chosen, not run** (F-126 partial, ADR 1106). It is the NASA Low-Speed Centrifugal Compressor of NASA TP-3527. The comparison is registered before any run: pressure ratio 1.141 within 0.0016, torque-based efficiency 0.922 within 0.0055.
- **Its passage mesh exists** (F-1193 done, ADR 1158): `rcfd_mesh::radial_impeller` builds one of 20 passages with the tip gap of 0.254 cm. Blade nodes lie on the tabulated sections to 1.1e-16 m. The largest non-orthogonality is 78.4 degrees.
- **Rotor 37 is meshed with one gate missed** (F-133 partial, ADR 1230): 42 624 cells, published points within 0.12 mm, skewness 0.19, but non-orthogonality 83.0 degrees against 70, in 24 thin cells of the tip gap behind the sharp leading edge.
- **Interfaces on transient and coupled solvers** (ADR 1109): the frozen rotor runs on `piso`, `pimple` and `coupled`, the mixing plane on `pimple` and `coupled`, opt-in by `sources.<n>.transient_coupled` and `mixing_plane.transient_coupled`. Taylor-Couette flow is within 7.7e-3 and 8.3e-3 of the wall speed (limit 2e-2). The comparison with `simplec` stands as a known miss (6.8e-3 against 1e-3); ADR 1109 puts it down to its own set-up.
- **Compressible mixing plane, library only** (ADR 1108): the mixed-out state, rothalpy across the change of frame and the downstream-velocity constraint. No solver calls them yet.
- **What the validation run still needs** (roadmap gap of F-126): the frozen rotor on a bladed passage, the compressible coupling of ADR 1108, and reports of energy-averaged total pressure and blade torque. The gap also names the passage mesh, which F-1193 has since delivered.
- **A blade from a solid case file** (F-593 done, ADR 0876): the mesh source `generator = "fan_blade"` and the load `kind = "centrifugal"`. The run has the library's bits.
- **Campbell table of the blade** (F-406 partial, ADR 1118): from rest to 4000 rpm with `[rotating]`; seven tied blades on a hub equal the full rotor within 4.5e-10. The missed clause cannot be met as written: at a tenth of the resonance frequency the response is 1.02 % above the static one against a limit of 1 %, and the first mode alone is amplified by about 1 %.
- **A published rotating beam** (F-971 partial, ADR 1119): 7 of 8 frequencies of Banerjee and Kennedy (2014) within 5e-4; the eighth is off by 5.5e-4.

## ADRs

| ADR | Date | Kind | Item | Question | Outcome | Superseded by |
|---|---|---|---|---|---|---|
| [0852](../../docs/adr/0852-f593-registration-fan-blade-and-centrifugal-load-in-the-solid-case-file.md) | 2026-11-29 | registration | F-593 | Fan blade and centrifugal load in the solid case file | partial by the lead: two checks met only after an amendment | 0876 |
| [0876](../../docs/adr/0876-f593-registration-adr-0852-checks-run-unamended.md) | 2026-11-29 | registration (re-run) | F-593 | ADR 0852 run unamended | done |  |
| [1106](../../docs/adr/1106-f126-registration-public-compressor-case-nasa-lscc.md) | 2026-12-16 | registration | F-126 | A public compressor case | partial; chosen and recorded, not run |  |
| [1108](../../docs/adr/1108-f126-registration-compressible-mixed-out-state-rothalpy-and-downstream-velocity.md) | 2026-12-16 | registration | F-126 | Compressible mixed-out state, rothalpy, downstream velocity | partial; library only; the entropy check passed only on equal band areas |  |
| [1109](../../docs/adr/1109-f126-registration-frozen-rotor-and-mixing-plane-on-the-transient-and-coupled-solvers.md) | 2026-12-16 | registration | F-126 | Interfaces on the transient and coupled solvers | done for its part; F-126 stays partial |  |
| [1118](../../docs/adr/1118-f406-registration-fan-rotor-campbell-bladed-hub-blade-passing.md) | 2026-12-16 | registration | F-406 | Campbell table, bladed hub, blade-passing response | partial; 1.02 % against 1 % |  |
| [1119](../../docs/adr/1119-f971-registration-a-published-rotating-cantilever-reproduced-by-the-solid-solver.md) | 2026-12-16 | registration | F-971 | A published rotating cantilever | partial; 5.5e-4 against 5e-4 |  |
| [1158](../../docs/adr/1158-f1193-registration-lscc-impeller-passage-mesh.md) | 2026-12-16 | registration | F-1193 | The impeller passage mesh | done |  |
| [1230](../../docs/adr/1230-f133-registration-rotor37-passage-mesh.md) | 2026-12-16 | registration | F-133 | The Rotor 37 passage mesh | partial; 83.0 against 70 degrees |  |

> [!warning] Contradiction — F-126's gap and F-1193
> `docs/roadmap.json` lists "the impeller passage mesh with tip gap (F-1193)" among what the run of F-126 is missing. The same file has F-1193 as done (ADR 1158). The gap text is older.

## The plan and the state

[docs/fan-project-breakdown.md](../../docs/fan-project-breakdown.md) has not changed since the last ingest, and its status tables are older than the work above. Part C2 (a transient sliding-mesh solve) is "missing" there; the case tree runs one since ADR 0637, though not on a bladed fan. Details are on [[doc-fan-project-breakdown]].

## Open questions

- ADR 1118 question 1: rewording the clause of F-406. ADR 1118 proposes a follow-up that compares with the modal amplification instead.
- F-133: another mesh topology at the blade edges; no y+ check on a converged solution exists.
- The feature registry does not know the keys of ADR 1109 (F-126 gap).

## Related

- [[fan-01]], [[f-126]], [[fan-passage-mesh]], [[frozen-rotor-and-mixing-plane]], [[mrf]], [[computer-fan-target]]
- [[adr-thread-fan01-design-point]], [[adr-thread-fan01-rotating-solve]], [[adr-thread-structural-case-file-and-fan-blade]], [[adr-thread-structural-rotordynamics]]
- [[adr-thread-mesh-recipes-and-build-mesh]] (the `axial_fan_sector` and `fan_blade` families), [[adr-thread-sliding-mesh-rotor-stator]], [[sliding-mesh]]
- [[adr-thread-rom-reference-fan-and-c-grid]] (the earlier fan passage meshes)
- [[roadmap-moving-meshes-rotors-and-coupling]]
