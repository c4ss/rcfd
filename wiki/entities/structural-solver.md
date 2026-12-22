---
type: entity
tags: [structural, fem, solver]
sources: [doc-structural-solver, doc-cosimulation-protocol, doc-acoustics, doc-product, doc-roadmap-overview, adr-thread-structural-case-file-and-fan-blade, adr-thread-structural-incompatible-hex8-rule-l, adr-thread-structural-hyperelastic-and-follower, adr-thread-structural-plan, doc-milestones-json, adr-thread-simulation-milestones-validation, doc-solid-case-file, adr-thread-solid-case-analyses-and-materials, adr-thread-solid-case-regions-and-shells, adr-thread-structural-partials-rerun]
builds_on: [finite-element-method-basics, linear-elasticity, modal-analysis, isoparametric-elements-and-quadrature, stress-recovery, substructuring-and-craig-bampton]
created: 2026-11-22
updated: 2026-12-22
status: draft
---

# Structural solver (FEM)

**What it is:** rcfd's finite-element structural solver for solid parts, the library crate [[rcfd-fem]]. "Early-stage software. Nothing in it is validated against a measured blade or a measured fan" ([[doc-structural-solver]]).
**Where:** `crates/rcfd-fem/`; glue modules in `rcfd-post` (`solid_coupling`, `solid_dynamic`, `solid_acoustic`); user page `docs/structural-solver.md`; the solid case file `docs/solid-case-file.md`.

## Details

- **Entry points:** Rust; the [[solid-case-file]], run by the library, by `rcfd solid` and by the MCP tools `solid_check` and `solid_run` (F-405 done, ADR 0873); a run of a project (F-990, ADR 0840) ([[adr-thread-structural-case-file-and-fan-blade]]). ~~"There is no CLI command and no MCP tool for the structural solver yet"~~ (still written in [[doc-structural-solver]]). No `[solid]` table in the flow case (F-404) ([[doc-structural-solver]]).
- **Basic tier** (ADR 0270) in the code: linear elastostatics and modal analysis, Tet4 / Hex8 / Tet10 (and Hex20), meshes from box builders, FV meshes, the tet mesher and Gmsh; loads incl. centrifugal and thermal strain; direct and PCG solves; stresses; consistent mass; `.vtu` output. ~~Five basic items partial by a missed check: F-378, F-381, F-383, F-384, F-386~~ ([[doc-structural-solver]]). At d9f1af34a only F-378 and F-381 are partial; F-383, F-384 and F-386 are done ([0875](../../docs/adr/0875-f383-registration-adr-0284-checks-run-unamended.md), [0893](../../docs/adr/0893-f384-registration-adr-0436-checks-run-unamended.md), [0849](../../docs/adr/0849-f386-registration-tet10-residual-floor.md); [[adr-thread-structural-partials-rerun]]).
- **Intermediate and advanced tiers** (ADR 0290, 0310) added item by item: beams (Beam2, warping), shells (Shell3, Shell4, laminated), orthotropic / viscoelastic / creep / hyperelastic / J2 materials, cyclic symmetry, superelements and Craig-Bampton, buckling, harmonic and random response, rotor dynamics (Coriolis, whirl, Campbell, bearings), Newton and arc-length, contact, fatigue, fracture, multigrid and smoothed-aggregation CG, `rcfd-dist` and CUDA solves (F-433) ([[doc-structural-solver]]).
- **Counts:** 259 items done, 69 partly done, 27 not started at d9f1af34a ([[doc-roadmap-overview]]). Before: hand-written summary "307 roadmap items ... as of 2026-11-18: 152 done, 129 partial, 26 todo"; the generated list on the same page has ~~154~~ 156 done items at 09647baa (F-616 and F-850 added) ([[doc-structural-solver]]).
- **Fan-blade demonstration** (F-387, ADR 0500): one blade of `ComputerFan::default()` clamped at the hub, Tet10, nominal PBT-like material (E = 2.5 GPa, nu = 0.38, 1300 kg/m^3, "round numbers, not data"), 2000 rpm and 50 Pa; first frequency 188.8 -> 186.1 Hz coarse to fine; reactions balance to about 1e-11. "They do not show that a real fan blade has these frequencies or deflections" ([[doc-structural-solver]]).
- **Validated against publications:** hinged cylindrical roof limit load 2222.4 N vs 2226.3 N of Sze, Liu and Lo (2004), 1.8e-3 below (F-610); other checks are closed forms ([[doc-structural-solver]]).
- **Coupling with the flow:** one-way face forces (F-385); `StaticSolid` (massless, mock fluids only) and `DynamicSolid` as co-simulation participants; the elastic bar connected to the flow (F-401, ADR 0434) ([[doc-structural-solver]], [[doc-cosimulation-protocol]]). See [[cosimulation-protocol]].
- **Radiated sound** of a vibrating structural surface (ERP, baffled plane) lives in `rcfd_post::solid_acoustic` ([[doc-acoustics]]).
- **Plan approval:** ADR 0270 approved 2026-11-12 with ADR 0290 and 0310 ([[doc-roadmap-overview]]).

> [!warning] Contradiction — structural solver exists?
> [[doc-product]] says a structural solver "does not exist"; [[doc-structural-solver]] documents a large library with 150+ done items (already flagged on [[overview]]).
>
> **Settled as far as ADR 0354 to 0518 allow (p3-structural-a, 2026-11-22):** the solver exists as a library (`rcfd-fem` plus `rcfd_api::solid_case`). It has static, modal, buckling, transient, harmonic, rotating and nonlinear analyses, `.vtu` stress output and a solid case file ([[adr-thread-structural-case-file-and-fan-blade]]). It is ~~not reachable from the CLI, MCP or the flow case (F-405 and F-404 todo; ADR 0438 Q3)~~ reachable from the CLI and MCP since ADR 0873, not from the flow case (F-404 todo). So the PRODUCT.md sentence is wrong about the solver but right that the Studio cannot reach stress results today. The full callout is on [[roadmap-structural-solver]].
>
> **From ADR 0519 to 0746 (p3-structural-b, 2026-11-22):** confirmed. The second half adds finite-strain elements, hyperelastic materials, contact, fracture and rotor paths, and names "the solid case's output" as an approved target for the driver's inertia (F-842, ADR 0719) ([[adr-thread-structural-incompatible-hex8-rule-l]], [[adr-thread-structural-hyperelastic-and-follower]]). The part that is still true: the Studio has no stress or strain colouring; its capability inventory lists only flow-case keys and its sources have no stress view at the snapshot ([[roadmap-structural-solver]]).
- **From a case file since December 2026:** nearly every analysis, material and region type of the library ([[adr-thread-solid-case-analyses-and-materials]], [[adr-thread-solid-case-regions-and-shells]]).
- **Fan rotor** (F-406, ADR 1118; partial): Campbell table to 4000 rpm, seven blades on a hub, response at an engine-order crossing ([[doc-structural-solver]]). The milestone below now stands at 29 of 39 done, 86 %, not met ([[doc-roadmap-overview]]).
- **A milestone of its own (2026-11-23):** `fan-structure`, "Structure and vibration of a fan rotor" (ADR 0779, F-875): headline F-387 (done), F-406 and F-436 (not started); 39 member items, 21 done, 14 partly done, 4 not started, 72 %, not met. Its reference says "no measured or published datum of this blade, rotor or frame is recorded" ([[doc-milestones-json]], [[adr-thread-simulation-milestones-validation]]).
- **Reduced parts from a case file (2026-11-23):** the solid case file gains `[reduction]` and `[superelements.<name>]` (F-616, ADR 0785), equal to the library in bits; a nonlinear static analysis is still not in the case file, which stopped F-842 before code (ADR 0780) ([[adr-thread-structural-case-file-and-fan-blade]], [[solid-case-file]]).

## ADR threads (2026-11-12 to 2026-11-14)

- [[adr-thread-structural-verification-elements]], [[adr-thread-structural-linear-solvers]], [[adr-thread-structural-modal-buckling-cyclic]], [[adr-thread-structural-rotordynamics]], [[adr-thread-structural-dynamics-harmonic]], [[adr-thread-structural-fatigue-and-radiated-sound]], [[adr-thread-structural-beams-shells]], [[adr-thread-structural-materials-nonlinear]], [[adr-thread-structural-contact]], [[adr-thread-structural-fsi-coupling]], [[adr-thread-structural-case-file-and-fan-blade]].
- Concepts: [[cyclic-symmetry]], [[campbell-diagram]], [[mpc-transformation]], [[mutation-testing]].
- Most items in these threads are partial without a numeric miss. The usual cause is a mutation that was not caught, or a check met only after an amendment, and the gap reads "The maintainer decides done" ([[roadmap-structural-solver]]).
- **The plan and the basic tier** (job p3-records-b): [[adr-thread-structural-plan]] (ADRs 0270, 0290, 0310 and the 49 stubs that stayed PLANNED, each mapped to its item and registration) and [[adr-thread-structural-basic-tier]] (the 17 registrations under the plan's own numbers: crate, elements, direct solver, assembly, loads, recovery, output, orders, thermal strain, CG, eigensolver, modal, static participant, scaffold, Hex20, MPCs, elasticity AMG).

## Builds on

- [[finite-element-method-basics]]: shape functions, element stiffness, assembly.
- [[linear-elasticity]]: Hooke's law and the small-strain tensor.
- [[modal-analysis]]: natural frequencies and mode shapes.
- [[isoparametric-elements-and-quadrature]]: mapped elements and Gauss quadrature.
- [[stress-recovery]]: Gauss-point stresses, averaging, patch recovery.
- [[substructuring-and-craig-bampton]]: static condensation and component mode synthesis.

## Related

- [[rcfd-fem]]
- [[roadmap-structural-solver]]
- [[cosimulation-protocol]]
- [[aeroacoustics]]
- [[fan-passage-mesh]]

## Open questions

- ~~Case-file keys for the fan blade and centrifugal load are proposed in ADR 0505 and "wait for the maintainer" ([[doc-structural-solver]]).~~ Approved by the maintainer on 2026-11-18 under the additive-golden-edit class rule, "The item may be issued" (ADR 0505 answers). ~~They are not built at snapshot 2e94e5ef~~ Built: F-593 is done, ADR 0876 ([[adr-thread-structural-case-file-and-fan-blade]]).
- ~~CLI subcommand and MCP tool for the solid file (F-405; ADR 0438 Q3) are still the maintainer's step~~ Done, ADR 0873 ([[adr-thread-structural-case-file-and-fan-blade]]).
- The fan-rotor demonstration is partial (F-406) and the one on the polymer blade not started (F-436); and no public coupled benchmark (F-434) ([[doc-structural-solver]]).
