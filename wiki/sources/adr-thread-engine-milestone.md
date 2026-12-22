---
type: source
tags: [adr-thread, engine, scoping, port-flow, milestone]
sources: []
origin: docs/adr/ (ADR list below)
origin_commit: d9f1af34a
created: 2026-12-22
updated: 2026-12-22
status: draft
---

# ADR thread: a four-stroke engine in stages, beginning with a valve (ADRs 1220 to 1223)

**Origin:** the ADRs in the table below, `docs/adr/` at d9f1af34a.
**Kind:** ADR thread (one scoping record, one record of references and two registrations), December 2026.
**How read:** ADR 1220 was read up to its list of candidate items; the result sections, amendments and addenda were read in full, and the numbers here come from them; the designs were read by a script-made digest only. ADR 1221 is ingested through its data section, [[doc-reference-data-e1-valve]].

On 2026-12-16 the maintainer asked what it would take to simulate a four-stroke spark-ignition engine. ADR 1220 compared that with the code, split the work into eight stages that each stand alone, and listed 27 candidate items, E1 to E27. The first stage is steady flow through a valve that does not move.

## Current state

- **The candidates have no F-numbers yet.** No item in `docs/roadmap.json` names ADRs 1220 to 1223 at d9f1af34a, and ADR 1220 holds no answers to its seven questions.
- **Many blocks exist, and they do not combine** (ADR 1220). The compressible solvers carry no turbulence. Species need constant density. A moving mesh is either incompressible and laminar, or compressible and inviscid. Particles need constant fluid properties. Layering works on a box only. There were no engine reports, and no 3D port mesh with wall layers.
- **Built for stage 1:** the reference record of the Thobois and Graftieaux valve (E1, ADR 1221), the flow and discharge coefficients of a port (E2, `rcfd_post::port_flow`, ADR 1222) and an axisymmetric valve mesh (E3, `rcfd_mesh::valve_axisym`, ADR 1223). The comparison itself is E4, ADR 1224, which does not exist at this commit.

| Stage | Content |
|---|---|
| 1 | Steady port flow at fixed valve lifts |
| 2 | Optimising the intake |
| 3 | A variable-density carrier, then cold flow in a closed cylinder with a moving piston |
| 4 | Spray, in a fixed chamber and then in the cylinder |
| 5 | A valve that moves and closes |
| 6 | Pressure waves in the manifold |
| 7 | Turbulent compressible combustion, ignition and knock |
| 8 | Heat into the parts, emissions, durability |

What ADR 1220 recommends, none of it decided: the Thobois valve first and the TCC-III engine from stage 3; turbulence and species in the variable-density pressure-based solver; and a new mesh at chosen moments for the closing valve.

## ADRs

| ADR | Date | Kind | Item | Question | Outcome | Superseded by |
|---|---|---|---|---|---|---|
| [1220](../../docs/adr/1220-engine-milestone-scoping-record.md) | 2026-12-16 | scoping record | E1 to E27 | What is missing for an engine? | eight stages; seven questions open |  |
| [1221](../../docs/adr/1221-engine-e1-valve-flow-reference-record.md) | 2026-12-16 | record of references | E1 | The axisymmetric valve in a sudden expansion | recorded |  |
| [1222](../../docs/adr/1222-engine-e2-registration-port-flow-metrics.md) | 2026-12-16 | registration | E2 | Flow, discharge, swirl and tumble measures of a port | partial: every check met, one only after amendment 1 (the refusal at zero inertia) |  |
| [1223](../../docs/adr/1223-engine-e3-registration-axisymmetric-valve-mesh.md) | 2026-12-16 | registration | E3 | An axisymmetric valve mesh | done |  |

## Key numbers and limits

- **ADR 1222:** every check is met within 1e-12; five mutations caught. Equation 6 of Theodorakakos 2024 is printed with a wrong sign, and the module uses the sum.
- **ADR 1223:** V1 at most 3.91e-15; largest non-orthogonality 52.006 degrees (limit 70); 4 of 4 mutations caught. Four of the inputs of the Thobois valve had to be filled in, and the cone of the seat and the fillet cannot be represented.

## Open questions

- The seven questions of ADR 1220, among them the first geometry, the solver that gets turbulence and species, data without a licence, and how the valve closes.
- ADR 1222 question 1.

## Related

- [[doc-reference-data-e1-valve]], [[rcfd-post]], [[rcfd-mesh]], [[mesh-generators]], [[dynamic-mesh]], [[adr-thread-layering-remeshing-ale]], [[adr-thread-combustion-references]]
- [[roadmap-compressible-flow-and-acoustics]], [[roadmap-post-processing-and-output]]
- [[adr-thread-early-physics-models]] (variable density, real gas, reactions)
