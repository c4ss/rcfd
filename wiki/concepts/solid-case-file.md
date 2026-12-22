---
type: concept
tags: [interface, structural, case]
sources: [doc-solid-case-file, doc-case-schema-reactor-fwh-files, adr-thread-structural-case-file-and-fan-blade, adr-thread-solid-case-analyses-and-materials, adr-thread-solid-case-regions-and-shells]
created: 2026-11-22
updated: 2026-12-22
status: draft
---

# Solid case file

A TOML file for a solid model, linear or nonlinear, of [[rcfd-fem]], separate from the flow [[case-file]]: the flow reader refuses it and the solid reader refuses a flow case (F-386, ADR 0438) ([[doc-solid-case-file]]).

## How rcfd uses it

- Run by the library function `rcfd_api::solid_case::run_solid_case_file(path, out_dir)`, or `run_solid_case_any` for the later tables; ~~"There is no CLI subcommand or MCP tool for it yet"~~ by `rcfd solid <file>` and by the MCP tools `solid_check` and `solid_run` (F-405, ADR 0873), and as a run of a project (F-990, ADR 0840) ([[doc-solid-case-file]], [[adr-thread-structural-case-file-and-fan-blade]]).
- ~~Static or modal analysis~~ About a dozen analyses, at most one per case: static, modal, buckling, pre-stressed, rotating, cyclic, harmonic, transient, random, fatigue, time stepping, nonlinear ([[adr-thread-solid-case-analyses-and-materials]]); direct or CG solver; outputs a `.vtu` and a `rcfd-solid-report/1` JSON report ([[doc-solid-case-file]]).
- One of several input formats besides the flow case: reactor cases and FW-H surface files also have their own JSON documents ([[doc-case-schema-reactor-fwh-files]]).
- **Reduced parts and superelements (F-616, ADR 0785, 2026-11-23):** two tables, both off unless given. `[reduction]` (`interface`, `modes`, `interface_enrichment`, `file`) turns a case into a part case that writes a reduced part file and solves nothing; `[superelements.<name>]` (`file`, `set`) attaches part files to node sets of a host case, which then runs a static (direct solver) or modal analysis. Both are run by `run_solid_case_any`; `run_solid_case_file` refuses them and names it. "A case without them runs as before, bit for bit." Not available with superelements: stresses and reactions, displacements inside a part, a CG solver, a harmonic analysis ([[doc-solid-case-file]], [[adr-thread-structural-case-file-and-fan-blade]], [[substructuring-and-craig-bampton]]).
- **What an element set can be:** solid, a shell section, left out of the model, rigid, or load only ([[adr-thread-solid-case-regions-and-shells]]).
- **What the file still cannot ask** (2026-12-22): temperatures and load histories, the shift function of a Prony material, cylindrical material axes, counted or spectral fatigue (F-605), complex cross-spectra ([[doc-solid-case-file]]). ~~A nonlinear static analysis~~ (F-973, done) and ~~further keys of `[reduction]`~~ (F-889, done) are in ([[adr-thread-structural-case-file-and-fan-blade]]).

## Related

- [[rcfd-fem]], [[case-file]], [[located-error]]

## From the ADR threads

- ADR 0438 (F-386) gives the sections `[mesh]` (box hex8 / tet4 / tet10 or Gmsh `.msh`), `[node_sets.<name>]` (inclusive box), `[materials]`, `[constraints]`, `[loads]` (traction, pressure, nodal_force, gravity), `[analysis]` static or modal, `[solver]` direct or cg (block_jacobi, ic0, ic_fill, amg, amg_quadratic, amg_quadratic_smoothed) and `[output]`. A14 missed: the iterative route on the Tet10 file cantilever stops at a residual floor of 5.7e-10 to 6.2e-10 against 1e-10 ([[adr-thread-structural-case-file-and-fan-blade]]).
- Keys `[mesh] generator = "fan_blade"` and `[loads.<name>] kind = "centrifugal"` (axis, origin, speed in rad/s) were proposed in ADR 0505 and approved on 2026-11-18. ~~They are not built at the snapshot (F-593 partial)~~ They are built (F-593 done, ADR 0876) ([[adr-thread-structural-case-file-and-fan-blade]]).
- A `[fatigue]` section with mean and alternating loads exists since ADR 0872; the broadband life of a random stress (F-605, approved on 2026-11-18, ADR 0516 answers) is still todo. The next keys are quoted as they stood then; `formulation = "bbar"` exists now for elastic and hyperelastic materials (F-621, F-1010), and `step = "energy_momentum"` in `[nonlinear]` (F-1142). `[contact]` (F-427), `step = energy_momentum` (F-570), `formulation = bbar` (F-587) and `[structural] geometric_terms = full` (F-558) are open maintainer questions ([[adr-thread-structural-fatigue-and-radiated-sound]], [[adr-thread-structural-materials-nonlinear]], [[adr-thread-structural-contact]], [[adr-thread-structural-beams-shells]]).
