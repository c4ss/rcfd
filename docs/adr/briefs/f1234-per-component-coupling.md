# Brief: F-1234 (lead, 2026-12-24)

Branch: f1234-per-component-coupling
Items: F-1234
ADR: 1506
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): done; 0; 1; 0; 163074

The lead gave this work in a message; the agent filed it here. The lead gave no size: it is the agent's, and its last value is the sum of the reading list.

## Goal

/goal F-1234, ADR 1506: "Per-component pressure coupling rAU_k = V/a_kk in the single-phase segregated kernels (PISO/PIMPLE, SIMPLE, variable density)".

Acceptance (roadmap): "Every limit not stated here is registered in the ADR before the run. An opt-in of the three kernels, the defaults bit-identical, takes the face coefficient sum_k n_k^2 interp(V/a_kk) and the cell correction with rAU_k; with it the variable-density pipe flow of ADR 1195's rows B2 and B10 (non-finite from step 6) stays finite with a Courant number <= 1 for 200 steps of 0.01 s, and ADR 1233's annulus with symmetry ends at lz = 0.1, nu = 1, dt = 0.01 gives a torque within ADR 1233's T0 limit of c; it replaces ADR 1195's proposed variable-density wedge diagnosis (one item for the family)."

The lead's rules: "Reuse VdSettings::per_component_rau, one name and one meaning in all three kernels, one case key, located errors where a mode does not support it (gravity, compressible, moving mesh if so). Read ADRs 1195 and 1233, F-127's notes, and F-1333 [...] and F-1226 first: say how the option relates to them. Check that it helps where it should and costs nothing elsewhere: one shipped fan sector steady and one transient box with the option on, against the default, with registered limits. At work beside you: F-1386 (amg.rs, precond.rs), F-1397 (pimple.rs flux of coupled faces, schema key), F-1392/F-1393 (vof.rs, schema): keep your edits in pimple.rs small and tell me about overlaps. Rules as before: brief and registration alone first, limits before runs and one decision rule without contradictions this time, defaults keep their bits, no edit of an existing test, golden or mutation patch, all patches checked, at least two mutations, additive inventory row then python scripts/studio_counts.py --write, proposal JSON, hand-back with tip and what is not proven."

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/adr/1479-f1228-registration-the-variable-density-solver-on-the-thin-wedge.md 14907
- docs/adr/1233-f1066-registration-solved-rotation-on-the-sliding-join-explicit.md 34474
- crates/rcfd-api/src/consistent_opts.rs 5726
- crates/rcfd-api/src/numbering_opt.rs 1273
- crates/rcfd-fv/src/simple.rs 90655

Total: 163074 bytes

Read in part, not counted: the pressure correctors and the pressure-lag map in `crates/rcfd-fv/src/pimple.rs`; ADR 1195 and ADR 1196, read whole for F-1228.
