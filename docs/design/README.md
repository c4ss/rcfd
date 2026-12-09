# Design docs

About 30 living pages, one per part of rcfd, each saying how that part works today and why. They replace the ADRs, which are
frozen (`docs/adr/`, see the [ADR index](../adr/index.md)). Most topics are stubs for now: each line names the existing page,
if there is one, and the frozen ADRs to distil the page from. When you write a page, put it in this folder as `<topic>.md`
and link it here.

## Core and numerics

1. Settings tree and case model: [ADR 0001](../adr/0001-settings-state-tree.md), [case schema](../case-schema.md).
2. Field storage and units: [ADR 0002](../adr/0002-field-storage.md).
3. Mesh data model and readers: [ADR 0011](../adr/0011-formats-and-registers.md), [mesh import](../mesh-import.md).
4. Mesh generation: [ADR 0030](../adr/0030-wave19b-meshing.md), [ADR 0047](../adr/0047-wave26b-hex-meshing.md), [meshing](../meshing.md).
5. Mesh quality and editing: [ADR 0018](../adr/0018-mesh-quality.md), [mesh quality](../mesh-quality.md).
6. Linear solvers: [ADR 0003](../adr/0003-parallel-strategy.md).
7. Pressure-velocity coupling (SIMPLE, SIMPLEC, PISO, coupled): [ADR 0010](../adr/0010-component-diagonal.md), [ADR 0029](../adr/0029-wave19a-coupled.md), [ADR 0084](../adr/0084-wave37a-sheared-mesh-simplec-linearisation.md), [ADR 0223](../adr/0223-f301-registration-consistent-piso-correctors-moving-mesh-lag-estimate-case-key-and-benchmarks.md).
8. Gradients, schemes and limiters: [ADR 0016](../adr/0016-wave13-numerics.md), [ADR 0190](../adr/0190-f256-registration-case-tree-wiring-of-the-gradient-options.md).
9. Time stepping and convergence control: [ADR 0023](../adr/0023-wave17a-convergence.md), [ADR 0043](../adr/0043-wave25a-temporal-accuracy.md), [ADR 0050](../adr/0050-wave27b-robustness-adaptive-stepping.md).
10. Boundary conditions: [ADR 0022](../adr/0022-bc-catalogue.md), [ADR 0006](../adr/0006-compressible-boundary-conditions.md).
11. Variable density, compressible flow and real gases: [ADR 0005](../adr/0005-variable-density-pressure-based.md), [ADR 0007](../adr/0007-real-gas-eos.md), [ADR 0009](../adr/0009-transient-variable-density.md).
12. Turbulence models (RANS, LES): [ADR 0014](../adr/0014-sa-and-turbulence-interface.md), [ADR 0015](../adr/0015-turbulence-finishing.md), [ADR 0026](../adr/0026-wave18a-les.md).
13. Heat transfer, CHT and radiation: [ADR 0024](../adr/0024-wave17b-cht.md), [ADR 0012](../adr/0012-lumped-zones-radiation.md).
14. Multiphase (VOF, mixture, cavitation): [ADR 0049](../adr/0049-wave27a-vof-free-surface.md), [ADR 0056](../adr/0056-wave29b-mixture-cavitation.md).
15. Particles: [ADR 0028](../adr/0028-wave18c-particles.md), [ADR 0057](../adr/0057-wave29c-lagrangian-extensions.md), [particles](../particles.md).
16. Reactor and combustion: [ADR 0013](../adr/0013-reactor-and-fwh.md), [ADR 0027](../adr/0027-wave18b-combustion.md).
17. Rotating machinery (MRF, rotor-stator interfaces): [ADR 0008](../adr/0008-mrf.md), [ADR 0055](../adr/0055-wave29a-rotor-interfaces-bcs.md), [ADR 0113](../adr/0113-wave44c-mrf-cyclic-seams.md).
18. Dynamic meshes and six-DOF motion: [ADR 0033](../adr/0033-wave20b-dynamic-mesh.md), [dynamic meshes](../dynamic-mesh.md).
19. Acoustics: [ADR 0013](../adr/0013-reactor-and-fwh.md), [acoustics](../acoustics.md).
20. Structural solver: [ADR 0270](../adr/0270-structural-solver-basic-tier-plan.md), [ADR 0271](../adr/0271-rcfd-fem-crate-and-solid-data-model.md), [structural solver](../structural-solver.md).
21. Fluid-structure coupling and co-simulation: [ADR 0256](../adr/0256-f139-registration-cosimulation-participant.md), [ADR 0307](../adr/0307-solid-table-in-the-flow-case-coupled-run.md), [co-simulation protocol](../cosimulation-protocol.md).
22. Distributed memory and GPU: [ADR 0058](../adr/0058-wave29d-distributed-parallel.md), [ADR 0038](../adr/0038-wave22-gpu-cuda.md), [GPU](../gpu.md).
23. User-defined functions: [ADR 0088](../adr/0088-wave38a-udf-hook-catalogue-v2.md), [UDF ABI](../udf-abi.md).

## Products and tools

24. Post-processing and export: [ADR 0048](../adr/0048-wave26c-post-catalogue-export.md), [interchange formats](../interchange-formats.md).
25. Command line and run control: [ADR 0031](../adr/0031-wave19c-restart-chain.md), [run control](../run-control.md).
26. Project folder, run service and time-series store: [ADR 0122](../adr/0122-wave47a-project-folder-library.md), [ADR 0123](../adr/0123-wave47b-run-service.md), [ADR 0124](../adr/0124-wave47c-time-series-field-store.md).
27. Workspace layer and MCP server: [ADR 0173](../adr/0173-workspace-layer-between-the-project-folder-the-mcp-server-and-the-studio.md), [ADR 0135](../adr/0135-wave48f-plugin-and-project-tools.md), [MCP tools](../mcp-tools.md), [service protocol](../service-protocol.md).
28. Studies, design loop and optimisation: [ADR 0034](../adr/0034-wave20c-study-python.md), [ADR 0067](../adr/0067-wave32c-design-loop.md), [ADR 0121](../adr/0121-wave46d-design-ledger-and-tolerance-study-driver.md), [design loop](../design-loop.md).
29. Studio (Electron app, Claude's canvas): [ADR 0800](../adr/0800-electron-studio-roadmap.md), [ADR 0801](../adr/0801-studio-web-dependencies-and-layout.md), [ADR 0803](../adr/0803-the-studio-as-claudes-canvas-record.md), [Studio guardrails](../studio-guardrails.md).
30. Validation, reference data and example projects: [ADR 0044](../adr/0044-wave25b-closure-accuracy-references.md), [ADR 0142](../adr/0142-wave48h-example-projects.md), [reference data](../reference-data.md), [validation data](../validation-data.md).
