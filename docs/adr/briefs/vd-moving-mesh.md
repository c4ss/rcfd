# Brief: F-1504, the variable-density solver on a moving mesh (lead, 2026-12-27)

Branch: vd-moving-mesh
Items: F-1504
ADR: 1663
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; not given; not given; not given; 170138

The lead gave this work as a message; the agent filed it here, leaving out paths of the working machine. The reading list and its sum are the agent's.

## Goal

/goal F-1504 is registered and its laminar form written on a branch with a hosted run dispatched, or a registered reason why not is reported.

## Reading list

- AGENTS.md 1851
- docs/process/agent-rules.md 16513
- docs/process/tolerances.md 2978
- docs/dynamic-mesh.md 77188
- docs/adr/0005-variable-density-pressure-based.md 12196
- docs/adr/0009-transient-variable-density.md 26440
- crates/rcfd-fv/src/ale.rs 11094
- crates/rcfd-api/src/vd.rs 21878

Beyond these: `crates/rcfd-fv/src/varden.rs`, the plan ADR 1661 (branch engine-example-plan, sections 1 and 2), ADR 1646 (branch vd-turbulence), ADR 0033 and the moving step of the incompressible solver.

## Task

> Item F-1504, ADR 1663: the pressure-based variable-density solver on a mesh that moves by stretching, on any mesh file. Today it is refused. No layering and no mesh builder.
>
> Commit the registration before any code: equations with mesh flux in mass, momentum and energy, geometric conservation, how the closed-volume pressure level is found when the volume changes, limits fixed in advance. Judged on general cases, never an engine. Laminar only; turbulence, species, particles and restart stay refused with a clear message. Include a planted fault that a test catches.
>
> Smallest code that does it, reusing the moving-mesh code of the incompressible solver. No new crate, no new tool. Do not edit existing tests, goldens, mutation patches or `baseline_hashes.rs`. If one would have to change, stop and report it with the exact text.

And, before the registration was committed:

> F-1504 is now written on the roadmap. Its acceptance binds your registration: closed cylinder of tetrahedra, p V^gamma within 2 percent, mass to 1e-12 per step (this replaces the 1e-10 of my brief), uniform flow to 1e-12, no change of bits without motion, planted fault. The k-omega SST clause comes after F-1503, so your part ends as "partial" with that clause open. If you hold a limit to be out of reach by rounding, do not weaken it: say so with the arithmetic and hand back.
