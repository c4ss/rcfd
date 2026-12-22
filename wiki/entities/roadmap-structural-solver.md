---
type: entity
tags: [roadmap, area]
sources: [doc-roadmap-json, doc-roadmap-overview, doc-product, doc-structural-solver, adr-thread-structural-verification-elements, adr-thread-structural-linear-solvers, adr-thread-structural-modal-buckling-cyclic, adr-thread-structural-rotordynamics, adr-thread-structural-dynamics-harmonic, adr-thread-structural-fatigue-and-radiated-sound, adr-thread-structural-beams-shells, adr-thread-structural-materials-nonlinear, adr-thread-structural-contact, adr-thread-structural-fsi-coupling, adr-thread-structural-case-file-and-fan-blade, adr-thread-structural-incompatible-hex8-rule-l, adr-thread-structural-hyperelastic-and-follower, adr-thread-structural-creep-and-temperature, adr-thread-structural-beam-warping, adr-thread-structural-fracture, adr-thread-structural-plan]
created: 2026-11-22
updated: 2026-12-22
status: draft
---

# Roadmap area: Structural solver

**What it is:** the 'Structural solver' line of work (Solver family) of the [[roadmap]], with every [[f-item]] in it ([[doc-roadmap-json]]).
**Where:** `docs/roadmap.json` (source of truth), categories in `scripts/roadmap_progress.py`.

## Synthesis

Written from the first 133 ADRs of the category (ADR 0354 to 0518, 2026-11-12 to 2026-11-14; job p3-structural-a). The other 133 (ADR 0519 onward) may extend this section.

- **A large library exists and runs, all of it in `crates/rcfd-fem`.** Between 2026-11-12 and 2026-11-14 the intermediate tier (plan ADR 0290) and much of the advanced tier (plan ADR 0310) were registered and built item by item. That covers Beam2, Shell4, Shell3 and laminates ([[adr-thread-structural-beams-shells]]), cyclic symmetry, buckling and the transformation path ([[adr-thread-structural-modal-buckling-cyclic]]), rotor dynamics with Coriolis, whirl, Campbell tables and bearings ([[adr-thread-structural-rotordynamics]]), transient, harmonic, random and Craig-Bampton dynamics ([[adr-thread-structural-dynamics-harmonic]]), Newton, J2, creep, viscoelastic and orthotropic materials ([[adr-thread-structural-materials-nonlinear]]), contact ([[adr-thread-structural-contact]]), fatigue and radiated sound ([[adr-thread-structural-fatigue-and-radiated-sound]]), and sparse direct, multigrid, rank and CUDA solves ([[adr-thread-structural-linear-solvers]]).
- **The checks are verification, not validation.** The registered checks are closed forms, manufactured solutions, observed orders, patch tests, bit-identities and mutation catches ([[adr-thread-structural-verification-elements]]). No ADR in this half compares against a measured structure.
- **Many items are partial without a numeric miss.** Often every acceptance clause is met, but a planned mutation was not caught or a check was met only after an amendment written after its run. The roadmap gap then reads "The maintainer decides done" (for example F-461, F-470, F-500, F-505, F-512, F-513, F-529, F-537, F-542, F-548, F-555, F-557, F-594; see [[mutation-testing]]). The numeric known misses that remain are listed on the thread pages. Examples: F-395's buckling factor 2.0135e-2 against 2e-2, F-396's flap-lag 1.9e-3 against 1e-4 Omega^2, F-422's residual hoop stress 2.6 percent against 2 percent, F-558's I-section LTB -19.2 percent.
- **Reach from outside Rust:** the [[solid-case-file]] runs static and modal analyses through `rcfd_api::solid_case::run_solid_case_file`. No CLI subcommand and no MCP tool exist: F-405 is todo, and ADR 0438 left them to the maintainer because each changes a golden file ([[adr-thread-structural-case-file-and-fan-blade]]). The fan-blade demonstration is done (F-387). The fan-blade case-file keys were approved on 2026-11-18 (ADR 0505 answers) but were not built at the snapshot.
- **Coupling with the flow** is shown only by library checks: the elastic bar with the PISO solver (F-401, partial) and the dynamic solid as a co-simulation participant (F-400, partial). F-404 (a `[solid]` table in the flow case), F-406 and F-436 (fan demonstrations) and F-434 (public coupled benchmark) are todo ([[adr-thread-structural-fsi-coupling]]).

> [!warning] Contradiction — does a structural solver exist?
> `PRODUCT.md` ([[doc-product]]) says stress and strain colouring "needs a structural solver, which does not exist". The ADRs of this area show that a structural solver library exists. It has static, modal, buckling, dynamic and nonlinear analyses, writes stresses to `.vtu` (F-377, F-512, F-521), and has a solid case file (F-386, ADR 0438) and a fan-blade demonstration (F-387, ADR 0500). What does not exist is any route from the Studio or the tools to that library: no CLI subcommand, no MCP tool (F-405 todo, ADR 0438 Q3) and no `[solid]` table in the flow case (F-404 todo). So the PRODUCT.md sentence is false about the solver and true about what the Studio can reach today ([[adr-thread-structural-case-file-and-fan-blade]], [[doc-structural-solver]]). This is a contradiction within the repo docs.

### Second half (ADR 0519 to 0746, 2026-11-14 to 2026-11-19; job p3-structural-b)

- **The advanced tier deepened rather than widened.** The second 132 ADRs mostly take existing capabilities to more elements and paths: shells and beams into the cyclic constraint, whirl and the full rotor ([[adr-thread-structural-modal-buckling-cyclic]], [[adr-thread-structural-rotordynamics]]); hyperelastic materials onto every linear path and the structural elements ([[adr-thread-structural-hyperelastic-and-follower]]); a 14-unknown warping Beam2 on every path with load height ([[adr-thread-structural-beam-warping]]); temperature fields and Arrhenius creep on the nonlinear paths ([[adr-thread-structural-creep-and-temperature]]); quadratic and mortar contact ([[adr-thread-structural-contact]]); fracture parameters ([[adr-thread-structural-fracture]]); supernodal factors and structural smoothed aggregation ([[adr-thread-structural-linear-solvers]]).
- **One long diagnostic chain.** 28 ADRs (2026-11-15 to 2026-11-17) follow the finite-strain incompatible-modes Hex8 from a spurious hourglass zero in compression, through the stabilisation "rule L", to a confined $16^3$ punch that rule L could not solve; the cause turns out to be a subcritical bifurcation of the global path plus a breakdown of one element's local mode iteration, and the chain ends with the warm-started local update measured as the candidate default ([[adr-thread-structural-incompatible-hex8-rule-l]]).
- **Default changes were approved and made.** On 2026-11-18 the maintainer approved Beam2 in the cyclic constraint by default (made by ADR 0744) and hyperelastic materials on structural elements by default (made by ADR 0746); on 2026-11-21 lifting the remaining beam-sector opt-ins (whirl paths, `full_rotor`), not made at the snapshot ([[adr-thread-structural-modal-buckling-cyclic]], [[adr-thread-structural-hyperelastic-and-follower]]). The stagnation acceptance as a default was held ("it waits until the fan path needs it", ADR 0619) ([[adr-thread-structural-materials-nonlinear]]). The warm-start default of the incompatible Hex8 is open ([[adr-thread-structural-incompatible-hex8-rule-l]]).
- **Case-file keys approved but not built.** Under the class rule for additive golden edits (2026-11-18) the maintainer approved keys for superelements and interface enrichment (F-616), hyperelastic materials (F-621), the warping unknown (F-625), the inertia and retry of the driver in the solid case's output (F-842) and an opt-in $J$-based creep variant; all are todo at the snapshot (2e94e5ef). Since 2026-11-23 F-616 is done (ADR 0785: `[superelements.<name>]` and `[reduction]` in the solid case file, with F-889 entered for further keys of the reduction), and F-842 was registered and stopped before code because the solid case file has no nonlinear static analysis (ADR 0780, todo) ([[adr-thread-structural-case-file-and-fan-blade]]). F-850, four supporting checks of reader trial 1, is done (ADR 0778) ([[adr-thread-structural-beam-warping]]). The line counts 156 done, 127 partial, 26 not started at 09647baa ([[doc-roadmap-overview]]). The threads of the approvals: ([[adr-thread-structural-dynamics-harmonic]], [[adr-thread-structural-hyperelastic-and-follower]], [[adr-thread-structural-beam-warping]], [[adr-thread-structural-incompatible-hex8-rule-l]], [[adr-thread-structural-creep-and-temperature]]). Follower, flutter, contact, temperature, creep and shell-gradient keys are recommended and not yet approved.
- **One check against a published reference:** the hinged cylindrical roof limit load against Sze, Liu and Lo (2004), `2226.3 N`, Shell4 `1.8e-3` and Shell3 `2.3e-3` below it (ADR 0716). Every other check in this half is a closed form, a derived semi-analytical reference, a twin model or a bit record; none compares against a measured structure ([[adr-thread-structural-beams-shells]]).
- **The PRODUCT.md question, from this half.** The second half confirms the contradiction above: it adds a whole nonlinear, contact, fracture and rotor library and names "the solid case's output" as an approved target (F-842, ADR 0719). What stays true is the Studio side: the Studio's capability inventory ([apps/studio-web/capabilities/inventory.json](../../apps/studio-web/capabilities/inventory.json)) lists only flow-case keys, none of the solid case, and the Studio sources under `apps/` have no stress or strain view, so the Studio has no stress or strain colouring at the snapshot (checked by text search in the snapshot for this ingest, not stated by an ADR).

## ADR threads



- [[adr-thread-structural-verification-elements]]: element verification, Hex20, curved meshes, B-bar Hex8, error estimate (12 ADRs)
- [[adr-thread-structural-linear-solvers]]: IC fill, elasticity multigrid, ranks and CUDA, sparse and supernodal $L D L^T$ (7)
- [[adr-thread-structural-modal-buckling-cyclic]]: modes, buckling, transformation path, cyclic symmetry (12)
- [[adr-thread-structural-rotordynamics]]: stress stiffening, Coriolis, whirl, Campbell, rotor on bearings (20)
- [[adr-thread-structural-dynamics-harmonic]]: transient, harmonic, damped modes, random vibration, Craig-Bampton (14)
- [[adr-thread-structural-fatigue-and-radiated-sound]]: fatigue, rainflow, Dirlik, ERP and Rayleigh integral (6)
- [[adr-thread-structural-beams-shells]]: Beam2, Shell4, Shell3, laminates, ties and joints (25)
- [[adr-thread-structural-materials-nonlinear]]: Newton driver, orthotropy, J2, viscoelasticity, creep, nonlinear transient (20)
- [[adr-thread-structural-contact]]: frictionless contact, interference and press fits (3)
- [[adr-thread-structural-fsi-coupling]]: failing participants, dynamic solid, one-way loads, flow-coupled bar, aero damping (10)
- [[adr-thread-structural-case-file-and-fan-blade]]: solid case file, fan-blade demonstration and mesher (4)

Second half (job p3-structural-b), new pages:

- [[adr-thread-structural-incompatible-hex8-rule-l]]: finite-strain incompatible-modes Hex8, stabilisation rule L, the $16^3$ punch path, the warm-start default question (28)
- [[adr-thread-structural-hyperelastic-and-follower]]: hyperelastic materials on every path and by default, follower loads, flutter, linear paths about a nonlinear state (17)
- [[adr-thread-structural-creep-and-temperature]]: F-bar creep drift at finite strain, temperature histories and fields, Arrhenius creep, shell temperature gradients (11)
- [[adr-thread-structural-beam-warping]]: the 14-unknown warping Beam2, lateral-torsional buckling, load height (11)
- [[adr-thread-structural-fracture]]: J-integral, interaction integral, curved and closed crack fronts (4)

Second half added as a section to existing pages: [[adr-thread-structural-modal-buckling-cyclic]] (+12), [[adr-thread-structural-beams-shells]] (+8, shells), [[adr-thread-structural-materials-nonlinear]] (+8, driver records and residual references), [[adr-thread-structural-contact]] (+7), [[adr-thread-structural-rotordynamics]] (+7), [[adr-thread-structural-linear-solvers]] (+7), [[adr-thread-structural-dynamics-harmonic]] (+6), [[adr-thread-structural-verification-elements]] (+4), [[adr-thread-structural-fatigue-and-radiated-sound]] (+2).
- [[adr-thread-structural-plan]]: the three tier plans (ADRs 0270, 0290, 0310) and the 49 stubs that stayed PLANNED, each mapped to its item, registration and thread (52; added by p3-records-b)
- [[adr-thread-structural-basic-tier]]: the 17 registrations under the plan's own numbers, ADRs 0271 to 0286, 0291, 0292, 0296, 0305 (F-370 to F-385, F-388, F-389, F-393, F-402; added by p3-records-b)

## Items

<!-- generated by tools/gen_roadmap_pages.py: begin (do not edit inside) -->

Generated from `docs/roadmap.json` and `scripts/roadmap_progress.py` at d9f1af34a on 2026-12-22.

**355 items:** 259 done, 69 partial, 27 not started.

| Item | Title | Status | ADRs | Milestones | Gap (what is missing now) |
|---|---|---|---|---|---|
| F-370 | Crate rcfd-fem: the data model of a solid model and the structured builders | done |  | fan-structure |  |
| F-371 | Solid mesh from the existing meshes: polyhedral mesh, tetrahedral mesher output, patches as surface sets, curved edges | done | 0413 | fan-structure |  |
| F-372 | Element library: linear tetrahedron, trilinear hexahedron, quadratic tetrahedron; isotropic elasticity matrix | done |  | fan-structure |  |
| F-373 | Sparse direct solver for symmetric positive definite matrices (envelope L D L^T after reverse Cuthill-McKee) | done |  | fan-structure |  |
| F-374 | Assembly, displacement constraints, nodal forces and the linear static solve; patch test | done |  | fan-structure |  |
| F-375 | Surface and body loads: traction, pressure, gravity, centrifugal load of a rotating part, body force field | done |  | fan-structure |  |
| F-376 | Stress and strain recovery: integration-point, element and nodal values; von Mises and principal stresses | done |  | fan-structure |  |
| F-377 | VTK output of a solid result: finite-element cells with point and cell data | done |  | fan-structure |  |
| F-378 | Verification by a manufactured solution: observed order of displacement and stress for the three elements | partial |  |  | The Tet4 case T L2 order is 1.7925 on the pair 8 to 16 against 1.8 (pre-asymptotic; 1.9176 one level finer by F-458, limit unchanged). Two mutations survive (body load on the stiffness rule; one-point Hex8, caught by F-459). Done is the maintainer's call. |
| F-379 | Closed-form benchmarks: cantilever bending and the thick-walled cylinder under pressure | done | 0433 |  |  |
| F-380 | Thermal strain: nodal temperature field, expansion coefficient, thermal load and stress | done |  | fan-structure |  |
| F-381 | Iterative route for larger models: CG with block Jacobi and incomplete Cholesky on the stiffness matrix | partial |  |  | Missed: incomplete Cholesky with zero fill needs 0.545 of block Jacobi's iterations against the limit 0.5 (0.535 heavy, 0.705 at L/h 10.7); IC(1) meets it at 0.372 (F-460) but IC(0) is unchanged. Done is the maintainer's call. |
| F-382 | Eigensolver for K x = lambda M x: dense Jacobi and subspace iteration on the direct factorisation | done |  | fan-structure |  |
| F-383 | Mass matrix and linear modal analysis of a solid model | done | 0875 | fan-structure |  |
| F-384 | One-way coupling 1: loads of the F-237 deck applied to the solid surface | done | 0436, 0893 |  |  |
| F-385 | One-way coupling 2: fluid face forces in process, and a static solid as a co-simulation participant | done |  |  |  |
| F-386 | A solid case file of its own and the library entry that runs it | done | 0438, 0849 | fan-structure |  |
| F-387 | Demonstration on a fan blade: static response to centrifugal and pressure load, and the modes at rest; user page | done | 0500 | fan-structure |  |
| F-388 | Scaffold of the intermediate tier: module layout, model extension data, element-trait extension points | done |  | fan-structure |  |
| F-389 | Quadratic hexahedron (Hex20) with its face loads, mass and the quadratic upgrade of a hexahedron box | done | 0976 |  |  |
| F-390 | Hex8 without locking: mean-dilatation (B-bar) and incompatible-mode formulations, opt-in per element block | done | 0493 |  |  |
| F-391 | Six unknowns per node: rotations in the DofMap, nodal moments, and a two-node shear-flexible beam element | done | 0417 |  |  |
| F-392 | Four-node shell element (flat facet, assumed shear strain): plates, housings and thin blades as surfaces | done | 0432 |  |  |
| F-393 | Linear multi-point constraints by a transformation, rigid sets with a reference point, elastic supports | done |  | fan-structure |  |
| F-394 | Cyclic symmetry: one sector of a rotor for statics and for modal analysis by harmonic index | done | 0386 | fan-structure |  |
| F-395 | Geometric (initial-stress) stiffness of solid elements: pre-stressed modal analysis and linear buckling | partial | 0390 | fan-structure | The second buckling factor is 2.0135e-2 from four times the first against the limit 2e-2, because the solid's K_sigma carries axial stress on rotating sections. The note says a follow-up settled this against a derived closed form (1.7e-4) and at L/h = 40 (0.52 percent), but not against the acceptance as written. The transformation path is refused. |
| F-396 | Modes of a rotating part: stress stiffening by the centrifugal pre-stress, spin softening, Campbell diagram | partial | 0403, 1115 | fan-structure | Clauses a3 (flap-lag identity at slenderness 20, 1.92e-3 against 1e-4) and a2 (radial bar, 1 - Q_1 = -0.0725 against 1) are missed as written by the physics of the solid; both are met in F-498's restated form. Open: the maintainer's reading of both (ADR 1115 questions 1 and 2, recommendation: F-498's form). |
| F-397 | Geometric nonlinearity: total Lagrangian solid elements, Newton iteration with load steps | done | 0404, 0904 | fan-structure |  |
| F-398 | Linear transient dynamics: Newmark and generalised-alpha integration, Rayleigh damping, load histories | partial | 0389 |  | Clause A8 is a known miss: at omega dt = 1e3 the generalised-alpha mode decays by 0.50785 and 0.80772, not by rho_inf within 1e-3 (it does at 1e6, 7.8e-5). The maintainer must decide whether to re-word the clause to the closed-form spectral radius (ADR 0389 Q1). Transformation path and prescribed motion histories are refused. |
| F-399 | Harmonic response by mode superposition: modal damping, static correction, effective mass, force harmonics | done | 0391 | fan-structure |  |
| F-400 | Dynamic solid as a co-simulation participant, on interface weights built from the two surfaces | partial | 0410 |  | The coupled frequency change between the matching and the 3:2 map is 6.3e-3 (ratio 4) and 2.4e-3 (ratio 0.5) against the limit 1e-3. The cause is non-consistent weights in the transposed projection. A follow-up measures it by face refinement (below 1e-3 from 8 x 8 elements with the projection). ADR 0410 questions Q1 to Q3 remain open. |
| F-401 | Two-way coupling of an elastic solid with the incompressible flow solver: the piston on an elastic bar | partial | 0434 |  | The registered viscous estimate of 0 was wrong in kind: the PISO step moves the tip by 8.3e-5 U at nu x 100, proportional to nu. The note says it is met at 1.0e-10 U with the opt-in component diagonal (F-531). Helper check H1 was met only after amendment 1. ADR 0434 questions Q1 to Q3 are open. |
| F-402 | Aggregation multigrid for elasticity: rigid-body modes as near-null space, as a preconditioner of CG | partial |  |  | On the slenderness-20 Tet10 cantilever (121 680 unknowns) AMG needs 79 iterations against the limit of 30 (twice the Hex8 count of 15). The first coarse level is 5 times coarser than on Hex8. The residual comparison was moved to 1e-8 because 1e-10 is below the rounding floor. Tet10 aggregation is a follow-up. Done is the maintainer's call. |
| F-403 | Solid case file: the analyses and model data of the intermediate tier | done | 0863, 0866 | fan-structure |  |
| F-404 | A [solid] table in the flow case and the library entry that runs the coupled case | todo |  |  |  |
| F-405 | Command-line subcommand and MCP tools for the solid solver (needs the maintainer: two golden files change) | done | 0873 |  |  |
| F-406 | Demonstration on the fan rotor: Campbell diagram of the blade, the bladed disc by cyclic symmetry, response to blade-passing forcing | partial | 1118 | fan-structure | Missing: the response at one tenth of the frequency within 1 percent of the static value (measured 1.02 percent; mode 1 alone is amplified by 1/(1 - 0.01), so the clause cannot hold with margin as written: ADR 1118 question 1). Not covered: Coriolis, a measured blade, a conformingly meshed hub. |
| F-408 | Scaffold of the advanced tier: module layout, material variants with a point context and a state layout, extension points of the Newton driver | done | 0440, 0884 | fan-structure |  |
| F-409 | Orthotropic elasticity with material axes, orthotropic expansion, and temperature-dependent properties from tables | done | 0452 | fan-structure |  |
| F-410 | Linear viscoelasticity: Prony series in time, complex modulus in frequency, time-temperature shift | done | 0485 |  |  |
| F-411 | Creep: power law with time hardening, implicit integration with a consistent tangent | done | 0489 | fan-structure |  |
| F-412 | Direct harmonic solve: complex symmetric factorisation, structural (hysteretic) damping, discrete dampers, base excitation | done | 0448, 0883 | fan-structure |  |
| F-413 | High-cycle fatigue: stress-life curves, mean-stress corrections, harmonic and counted histories, linear damage | done | 0449 | fan-structure |  |
| F-414 | Damped and complex modes: a dense eigensolver for general real matrices and the quadratic eigenproblem on a modal subspace | done | 0450 | fan-structure |  |
| F-415 | Coriolis term of a rotating part: gyroscopic matrix in the rotating frame and the Campbell table with split modes | partial | 0472 | fan-structure | Zero-speed frequencies against F-396 miss the 1e-10 limit on the ring (4.6e-10) and the beam (1.0e-10), because the F-396 rest eigenvalues differ from their vectors' Rayleigh quotients by up to 9e-10. Cyclic models are refused. Follow-ups F-554 and F-555 are open. |
| F-416 | Flexible rotor on bearings in the stationary frame: whirl, critical speeds, unbalance response, joined to the rigid-rotor model | done | 0476, 0910 |  |  |
| F-417 | Random vibration: response to force and base-acceleration spectra by modal superposition, root-mean-square stress | done | 0477 |  |  |
| F-418 | Radiated sound of a vibrating surface: equivalent radiated power and the Rayleigh integral of a baffled plane | partial | 0468 | fan-structure | Check E1 at k a = 10 met its 1e-12 limit but not the registered one-ulp probe condition (limit 751, not 1000, times the one-ulp change; rounding of a 14400-term sum). Radiation reactance and unbaffled or curved radiators are not covered. Follow-up F-551 is open. |
| F-419 | Three-node shell element (flat facet, assumed shear strain) for triangulated surfaces | done | 0454, 0911 |  |  |
| F-420 | Stress stiffening of beams and shells: buckling, pre-stressed modes and the Campbell table of a shell blade | done | 0473, 1117 |  |  |
| F-421 | Aerodynamic damping and added mass of a mode by prescribed motion of the wall (energy method) | partial | 0446 |  | The Womersley-5 real part missed in the registered run (8.5e-2) and was met only after amendments. The order companion of the Womersley-1 imaginary part is 0.68 against 0.8. The note says the Symmetry dissipation is addressed by F-531 and PISO stability by F-530. ADR 0446 questions Q1 to Q3 remain open. |
| F-422 | J2 plasticity with isotropic and kinematic hardening: radial return and consistent tangent | partial | 0475 |  | Residual hoop stress at the bore is 2.6 percent against 2 percent. The order of the last three residuals is 1.27 to 1.44 against 1.8. Both are known misses. No case-file key is added. Follow-ups F-560 and F-561 are open. |
| F-423 | Nonlinear transient dynamics: Newton iteration inside the Newmark and generalised-alpha step | partial | 0479 |  | The free spinning elastic bar check (a3, momentum conservation) missed because of the nonlinear instability of the trapezoidal rule. Mutation MU6 (driver ignoring in_residual_reference) is not caught. Follow-ups F-570 and F-571 are open. |
| F-424 | Follower pressure, arc-length continuation, and modes about a nonlinear equilibrium | done | 0480 |  |  |
| F-425 | Hyperelastic materials (neo-Hookean, Mooney-Rivlin) with a mean-dilatation element for near incompressibility | partial | 0541 |  | The small-strain clause is a known miss: 4.7e-6 (neo-Hookean) and 4.9e-6 (Mooney-Rivlin) against 1e-6. The note says the locking control with the full Hex8 was later measured by F-622 (15.6 at l_a = 1.10). Citations from memory are still to be checked. Follow-ups F-620 and F-621 are open. |
| F-426 | Tied non-matching meshes, shell and beam joints to solids, non-matching cyclic boundaries and nodes on the axis | done | 0456, 0977 |  |  |
| F-427 | Frictionless contact: node-to-surface with an augmented Lagrangian, rigid and deformable targets, interference fits | done | 0507, 0978 |  |  |
| F-428 | Laminated shell: layup stiffness, ply stresses and failure indices | done | 0496 |  |  |
| F-429 | Fracture parameters: J-integral by the domain form, stress intensity factor, crack-growth life | done | 0547, 0887 |  |  |
| F-430 | Substructuring: static condensation and fixed-interface component mode synthesis (Craig-Bampton) | partial | 0469 |  | Harmonic check H1 missed, as predicted: 0.997 against 1 percent limit at 8241 rad/s, with no axial mode kept and no residual flexibility of the interior load. Residual vectors with modes by cutoff, and reduced parts in an ordinary model, are follow-ups F-552 and F-553. |
| F-431 | Sparse L D L^T with a fill-reducing ordering, and its use by the static, buckling and modal solves | partial | 0447 |  | Check H1 (heavy record, 3e5-unknown clamped cube) was not run: nnz(L) would be 13.6 GB, not solved for memory. Checks A4 and A5 were met only after amendment 1. Mutations MU6, MU7 and MU9 survived. Done is the maintainer's call. Follow-up F-529 is open. |
| F-432 | Stress recovery by element patches and an energy-norm error estimate | partial | 0478 |  | Misses: Hex20 effectivity at n = 4 is 1.337 (outside [0.8, 1.2]); Tet10 distance from 1 grows from 0.0051 to 0.0083 between meshes 8 and 16; the tenth of largest indicators holds only 18 of 48 hole-edge elements. The recovered plate peak (1.41 percent) is met. Follow-up F-568 is open. |
| F-433 | Elasticity solves on the ranks of rcfd-dist and on the CUDA device | done | 0431 |  |  |
| F-434 | Public coupled benchmark (the elastic flag behind a cylinder): structural tests CSM1 to CSM3 and the steady coupled case FSI1 (needs the maintainer: reference values) | todo |  |  |  |
| F-435 | Solid case file: the materials, analyses and results of the advanced tier | done | 0869, 0872 | fan-structure |  |
| F-436 | Demonstration on the 120 mm fan: a polymer blade (orthotropy, temperature, creep, fatigue at a Campbell crossing) and the radiated power of the frame | todo |  | fan-structure |  |
| F-455 | Residual of the direct static solve on slender models, and iterative refinement | partial | 0397 | fan-structure | The 1e-14 relative residual after one refinement step is below the representability floor on all twelve cases (2.1e-13 to 1.8e-9). Strain energy against half the work misses 1e-12 on nine cases (1.6e-12 to 7.1e-10). The maintainer must decide on the proposed re-wording (backward error and twice the rounding floor; ADR 0397 Q1 and Q2). |
| F-457 | Scale-aware convergence test of the subspace eigensolver | done | 0354 | fan-structure |  |
| F-458 | Manufactured solution: the Tet4 traction-case L2 order on the pair 16 -> 32 as a registered check | done | 0365 |  |  |
| F-459 | Manufactured solution on distorted meshes: orders of Tet4, Hex8, Tet10 with moved interior nodes, and the Hex8 stiffness rule | done | 0355 |  |  |
| F-460 | Incomplete Cholesky at half the block-Jacobi iterations on the elastic cantilever: ordering and one level of fill | done | 0357 |  |  |
| F-461 | Element tests: the constant-strain patch test of Hex8 on a moved mesh | done | 0358, 0894 |  |  |
| F-462 | Scale-aware default of the modal analysis | todo |  |  |  |
| F-463 | Static solid participant: the failing solve in a later iteration as a registered check | done | 0361 |  |  |
| F-464 | Element tests: the moved-mesh check of the Hex8 patch test measures the stored mesh | done | 0362 |  |  |
| F-465 | Coupled step: a failing fluid in a later iteration as a registered check | done | 0364 |  |  |
| F-469 | Coupled step: failing-participant checks with a start state that does not use the restores at the start of an iteration | done | 0444 |  |  |
| F-470 | Elasticity multigrid on quadratic tetrahedra: aggregation that coarsens Tet10 like Hex8 | partial | 0370 |  | With the aggregation rule alone, CG with one V-cycle needs 31 iterations against the limit 30 (default 79). Mutation 'pass 2 over all neighbours' is equivalent on these meshes and not caught there. With quadratic_smoothed (F-477) 23 iterations are reached and the mutation is caught on graded Tet10 boxes. The maintainer decides done. |
| F-477 | Elasticity multigrid on quadratic tetrahedra: a smoother that brings Tet10 within twice the Hex8 count | done | 0375 |  |  |
| F-484 | Hex20 face loads through the model path | done | 0383 |  |  |
| F-485 | Hex20 cantilever with the beam-theory support and the bore stress on a refined mesh | done | 0385 |  |  |
| F-486 | Modal analysis on the transformation: linear constraints, rigid sets and supports in the modal analysis | done | 0384, 0927 |  |  |
| F-488 | Zero modes on the transformation: the eigenvalue measure against the shift and the explicit-shift report | done | 0399 |  |  |
| F-489 | Cyclic symmetry: harmonic loads and rigid sets at a non-zero harmonic index | done | 0395 |  |  |
| F-490 | Transient integrator on the transformation path and with prescribed motion histories | done | 0393 |  |  |
| F-491 | Static correction of the harmonic response for free bodies and on the transformation path | done | 0400 |  |  |
| F-492 | Buckling factors of the knife-edge column against the solid's closed form (ADR 0390 known miss) | done | 0394 |  |  |
| F-493 | Pre-stressed modes and buckling on the transformation path (linear constraints, rigid sets, supports) | done | 0398, 0924 |  |  |
| F-495 | Refuse a mechanism in buckling on the transformation path (ADR 0398 known miss) | done | 0401 |  |  |
| F-496 | Refuse a mechanism that is not rigid in buckling on the prescribed path | done | 0402 |  |  |
| F-497 | Nonlinear driver: roll-back of a failed attempt as a registered check | done | 0406 |  |  |
| F-498 | Flap-lag identity of a rotating solid beam: the acceptance restated | done | 0408 |  |  |
| F-499 | Coriolis coupling of a rotating part: gyroscopic matrix, whirl modes and the Campbell table | done | 0411 |  |  |
| F-500 | Rotating modes of a cyclic sector at a harmonic index | done | 0407, 0905, 0916 |  |  |
| F-502 | Coupled frequency of the dynamic solid on non-matching interfaces: face refinement and map | done | 0412 |  |  |
| F-504 | Opt-in bilinear projection on quadrilateral interface elements | done | 0414 |  |  |
| F-505 | Whirl modes above the loss of stiffness: gyroscopic stabilisation | done | 0416, 0895 |  |  |
| F-506 | Sparse whirl solver for large rotating parts | done | 0427 |  |  |
| F-507 | Stationary-frame frequencies of a cyclic whirl table | done | 0419 |  |  |
| F-508 | Curved quadratic hexahedra on the quarter annulus | done | 0415, 0902 |  |  |
| F-509 | Bilinear projection selectable in the cosimulation case file | todo |  |  |  |
| F-510 | Odd-index instability of a rotating part on the model path | done | 0424 |  |  |
| F-511 | Whirl stability of a cyclic sector above the loss of stiffness | done | 0420 |  |  |
| F-512 | Beam results in the solid output: rotations as point data and VTK line cells | done | 0423, 0885 |  |  |
| F-513 | Beams on the transformation path: rigid sets joining a beam to a solid, supports and linear constraints on rotations | done | 0426, 0892 |  |  |
| F-514 | Distributed and body loads on beams | done | 0422, 0888 |  |  |
| F-516 | Beam output: refusal of a result with the model's count of unknowns in another layout | done | 0430 |  |  |
| F-518 | Beams on the transformation: a check that observes the entry refusal before the transformation is built | done | 0429 |  |  |
| F-519 | Sparse whirl state solver above the loss of stiffness | done | 0428, 0928 |  |  |
| F-520 | Accurate far-mode vectors of the sparse whirl state solver | done | 0442 |  |  |
| F-521 | Shell results in the solid output: VTK quad cells, rotations and the resultants as cell data | done | 0437 |  |  |
| F-522 | Shells on the transformation path and body loads on shells: rigid sets and supports on shell nodes, gravity and centrifugal loads | done | 0435 |  |  |
| F-523 | Deck pressure loads on non-parallelogram faces | done | 0441 |  |  |
| F-524 | Rotating plane-stress disc of Shell4 facets against the closed form | done | 0439 |  |  |
| F-525 | Nodal body-force fields and thermal loads on Shell4 | partial | 0445 |  | Known miss: the free-expansion displacement carries a rounding rigid in-plane rotation of 2.1e-10 alpha dT L against the limit 1e-12 (the soft drilling mode at the clamped node; no strain or stress). Layup thermal loads and a through-thickness gradient were not taken. |
| F-526 | Iterative solve of a solid case file to its tolerance, and the box bound | done | 0443 |  |  |
| F-527 | Through-thickness temperature gradient on Shell4 | partial | 0612 |  | Known miss: the free plate held at one node takes the curvature alpha g and zero moment within 3.4e-12 and 1.9e-12 at h/t about 5 against 1e-12, and 2.6e-10 at h/t about 50; a thick plate (h/t 1.7) meets 4.0e-13. Cause is rounding of the bending-shear solve growing as 3.5 (h/t)^2. Shell3, Layup shells and a case-file key not covered. |
| F-528 | Direct harmonic solve on the transformation path (constraints, rigid sets, elastic supports) and with pre-stress | done | 0543, 0874 |  |  |
| F-529 | Nested dissection and supernodal L D L^T for the sparse direct solver; heavy record of 3e5 unknowns | done | 0503, 0890 |  |  |
| F-532 | Damped modes: residual vectors for boundary dampers near the impedance | done | 0464 |  |  |
| F-533 | Fatigue block in the solid case file: life, damage rate and safety-factor fields | done | 1271 |  |  |
| F-534 | Fatigue: rainflow residue error and Gerber compressive-mean message | done | 0453 |  |  |
| F-537 | Orthotropic and tabulated materials on the modal, prestressed-modal and transformation paths | done | 0457, 0879 |  |  |
| F-539 | Allman membrane for Shell3 | partial | 0466 |  | The mixed Shell3 plus Shell4 membrane patch test misses (2.1e-1; a linear edge does not balance the drilling edge moments), so the model refuses such meshes, naming the element. The cantilever strip (0.99648 of beam theory) and Shell3 patch tests are met. Follow-up F-549. |
| F-540 | Consistent pressure on curved facet meshes | done | 0461 |  |  |
| F-541 | Shell3 on the remaining paths | partial | 0545 |  | Known miss KM1 as registered: the default multigrid, check_supported() and the default cyclic constraint refuse Shell4 and Shell3 alike, so there was no Shell4 check to repeat. Since then the opt-ins of F-628 (cyclic constraint, ADR 0556) and F-629 (smoothed-aggregation CG, ADR 0552) take both kinds and were checked on both; shells on the linear dynamic paths are F-630 (todo). One mutation (the Shell3 Green membrane on the shallow roof) is not seen here; ADR 0490 CY3 covers it. |
| F-542 | Orthotropic and tabulated materials on the rotating, buckling and transient paths | done | 0459, 0925 |  |  |
| F-543 | Joint couplings with consistent face weights | done | 0460 |  |  |
| F-544 | Cyclic symmetry with cylindrical material axes | done | 0462 |  |  |
| F-545 | Transient isotropic equivalence with a probed limit | done | 0463 |  |  |
| F-546 | Angle-weighted shell pressure on unstructured curved meshes | done | 0550 |  |  |
| F-547 | Pre-stressed modes with a cyclic constraint and per-point materials | done | 0465 |  |  |
| F-548 | Damped modes: flag the roots carried by the residual vectors | done | 0467, 0886 |  |  |
| F-549 | Drilling membrane for Shell4 matching the ANDES edge | done | 0470 |  |  |
| F-551 | Radiation reactance and surface pressure of a baffled plane: analytic self-face integrals of the Rayleigh kernel | partial | 0488 |  | One of eight mutations (the guard of an edge through the point, giving NaN) was not caught by the registered tests, since their error aggregation dropped NaN; caught only by a NaN-propagating copy after amendment 1. Sources (Wilton et al. 1984, Kinsler, Morse and Ingard, Pierce) are cited from memory, not re-read. Follow-up F-579. |
| F-552 | Craig-Bampton with residual vectors of the interior loads and kept modes chosen by a cutoff frequency | partial | 0474 |  | Clause H1 missed as predicted: harmonic error 0.494 at 15107 rad/s with the cutoff (1 percent up to half the lowest omitted frequency required), 1.04 at 8241 with five modes. One mutation (boundary-to-vector mass coupling set to zero) is not caught. Needs a restated harmonic clause (F-559). |
| F-553 | Reduced parts as superelements in an ordinary model | done | 0536 |  |  |
| F-554 | Zero-speed split frequencies against the Rayleigh quotients of the F-396 basis | done | 0484 |  |  |
| F-555 | Split Campbell table of a cyclic sector on the modal subspace | done | 0481, 0901 |  |  |
| F-556 | Diagnosis of the Shell3 rest stiffness of a twisted strip against Hex20 | done | 0483 |  |  |
| F-557 | Pre-stress of a static result on a model with both solid and structural elements | done | 0486, 0880 |  |  |
| F-558 | Moment, shear and Wagner terms of the beam geometric stiffness and the t^2/12 rotation terms of the shells | done | 0508 |  |  |
| F-559 | Craig-Bampton residual vectors of given load patterns and a harmonic acceptance at resonances | partial | 0511 |  | Two clauses missed as predicted by ADR 0511: frequencies below half the lowest omitted frequency within 1e-3 (5.0e-3 at 15027 rad/s) and off-resonance response within 1 percent (0.104 at 15778 rad/s). They hold only when the interface enrichment of F-603 (ADR 0532) is added. Open (maintainer): restate the clauses or take F-603. |
| F-560 | Convergence order of the Newton driver with plasticity: a reading for an active-set change | done | 0515, 0889 |  |  |
| F-561 | Thick sphere with J2 on a refined octant: residual hoop stress after unloading | done | 0512, 0929 |  |  |
| F-562 | Damped massless unknowns of a rotor solved as first-order unknowns | partial | 0504 |  | The registered tighter limits A2 (1e-8), B1r (1e-7) and the second half of N3 and A3 (1e-6) are not met and are recorded as ignored known-miss tests; against the existing whirl on the 1e-9 model the difference is 3.7e-7 and 2.0e-6, and whirl itself still refuses a massless damped unknown. |
| F-563 | Speed-dependent bearing coefficients in whirl, Campbell and response | done | 0498 |  |  |
| F-564 | Damped critical speeds as unbalance-response peaks and checked Campbell crossings | done | 0501 |  |  |
| F-565 | Random response in the case file and the CLI | done | 1278 |  |  |
| F-566 | Broadband fatigue of a random stress from its spectral moments | done | 0497, 0882 |  |  |
| F-567 | Complex cross-spectral matrices and frequency-dependent coherence of random loads | done | 0510 |  |  |
| F-568 | Error indicator per unit volume and the effectivity criterion near one | partial | 0616 |  | The hole clause misses: the top-density tenth holds 44 of 48 hole-edge elements, and ADR 0627 recommends retiring that criterion. The heavy record E1 was run once and met; it stays partial for P3 only. The note leaves the decision on the hole criterion open. |
| F-569 | Static correction vectors for the split modes of a sector index | partial | 0482 |  | The eta clause is met only on k = 0: err/eta reaches 2.62 on k = 1 to 3 against the 10 percent agreement. The second-order Ritz error of F-575 (schur_eta within 3.4e-4 of the measured error) was reported as the follow-up; two mutations that change only eta are seen only by the missed check. |
| F-570 | Energy-momentum conserving step (Simo and Tarnow) for nonlinear transient dynamics | done | 0514, 0973 |  |  |
| F-571 | Rounding floor of the total Lagrangian internal force under large rotation and translation | done | 0604 |  |  |
| F-572 | Arc-length with a follower reference load and an unsymmetric factor of the load stiffness | done | 0560 |  |  |
| F-573 | Follower pressure on shells | done | 0487, 0972 |  |  |
| F-574 | Warning for the constant-strain Shell3 membrane on warped meshes | done | 0537 |  |  |
| F-575 | Second-order Ritz error of the corrected sector split modes | done | 0492 |  |  |
| F-576 | Quasi-static viscoelastic time stepping on the Newton driver, with a temperature in the nonlinear transient integrator | done | 0499 |  |  |
| F-577 | The viscoelastic material in the direct harmonic solve and the damped modes | done | 0491 |  |  |
| F-578 | Geometrically nonlinear shells in the Newton driver | done | 0490, 0970 |  |  |
| F-579 | Mutual radiation impedance matrix of a baffled plane and the light-fluid added mass and damping of structural modes | done | 0538 |  |  |
| F-580 | Creep on the B-bar Hex8: point-wise stationary field of the thick cylinder | done | 0549, 0912 |  |  |
| F-581 | Creep with a temperature factor and load histories on the time-stepping driver | done | 0558, 0896 |  |  |
| F-582 | The viscoelastic material in the damped modes at a fixed frequency | done | 0495, 0898 |  |  |
| F-583 | The harmonic stress of a viscoelastic material in the direct harmonic solve | done | 0494 |  |  |
| F-584 | Corrected frequency and cheaper second-order Ritz error of the sector split modes | partial | 0527 |  | Two clauses miss: the perturbation schur_eta agrees with ADR 0492 only within 0.38 (16 of 34 within 1 percent, limit 1 percent), and its theta' is within 7.2e-7 of whirl_modes (43 of 48 within 1e-7). Cause is the second-order truncation with series ratio up to 0.62. Follow-up F-612. |
| F-585 | Corotated shells in the arc-length continuation and the nonlinear transient | partial | 0522 |  | The roof clause was 2.5 percent above the Hex20 solid reference (limit 2 percent), whose sequence does not converge. It is now met against the published value of Sze, Liu and Lo (2004) by ADR 0716 (F-610). The energy-momentum step, solve_in_time and buckling_factors still refuse shells. Done is the maintainer's call. |
| F-586 | The viscoelastic damped modes at each root's own frequency | partial | 0520 |  | Known misses: full basis 71 against the dense full space is 1.15e-8 (limit 1e-9), a model with a point dashpot 6.9e-9, and a residual-vector pseudo-mode needs 170 iterations (refused at 50). Pseudo-modes skipped in the iteration and a case-file key remain follow-ups (F-609). |
| F-587 | B-bar and F-bar Hex8 in the nonlinear driver (J2, creep, viscoelastic, geometric nonlinearity) | partial | 0506 |  | Growth bound C4 from 5 t* to 20 t* is missed at p: 6.0e-3 against 2e-3 (finite-strain drift of the bore); met only at p/10 (1.06e-4). The case-file key formulation = bbar covering the nonlinear paths is an open maintainer question. |
| F-588 | The Hex8 formulations on the remaining linear paths (temperature load, per-point materials, geometric stiffness, damped and direct harmonic solves, patch recovery) | done | 0525, 0903, 0906 |  |  |
| F-589 | First and fourth spectral moments of a random stress component for broadband fatigue | done | 0516 |  |  |
| F-590 | Benasciutti-Tovo broadband damage rate as a second method | partial | 0524 |  | The one-mode reduction to the narrow-band rate at zeta = 0.01 misses: 1.646e-2 for m = 3 and 3.106e-2 for m = 5 against 1e-2. Open for the maintainer: verify the fitted weight b against the 2005 paper, or amend the acceptance to 2 percent at zeta = 0.01. |
| F-591 | Laminated Shell4 under body loads and pre-stress (gravity, centrifugal, nodal body force, buckling and spin softening of a layup) | done | 0502 |  |  |
| F-592 | A temperature history on the quasi-static driver and the nonlinear transient integrator | done | 0526 |  |  |
| F-593 | Fan blade in the solid case file and a library blade mesher | done | 0505, 0852, 0876 | fan-structure |  |
| F-594 | Supernodal L D L^T in the modal, buckling and harmonic solves and on the transformation path | done | 0509, 0891 |  |  |
| F-595 | Coordinate nested dissection in the eigensolvers | done | 0531 |  |  |
| F-596 | The incompatible-modes Hex8 at finite strain (enhanced assumed strain, internal modes condensed in the Newton loop) | done | 0608 |  |  |
| F-597 | A finite-strain reference for the B-bar creep cylinder growth bound, and a Full-solve BBar-recovery locking control | partial | 0528 |  | No finite-strain reference was built; C4 at p stays the known miss and is only re-registered at p/10. The locking control misses its limits (Full force at the BBar solution 3.4e-2 against 1e-2 and 0.127 against 3e-2 as registered), and the displacement and creep-strain witnesses missed. |
| F-598 | Warping degree of freedom for Beam2 (14-DOF element) and the I-section lateral-torsional buckling | done | 0546 |  |  |
| F-599 | Interference fit through-thickness variation of the contact pressure (re-register I3 of ADR 0507) | done | 0513 |  |  |
| F-600 | A contact Newton order measure for short solves | done | 0519 |  |  |
| F-601 | Contact search and targets: bucket search, rigid cylinder and sphere targets, Hex20 and Tet faces | partial | 0540 |  | The Hertz problem on Hex20 and Tet10 contactors misses: the augmentation stalls at a gap of 5e-7 to 8e-6 against 1e-8 because the point contactor over-constrains a curved target. The case-file key is open. Follow-up F-623. |
| F-602 | Thick sphere with J2 on a 16-layer octant: residual hoop stress after unloading | done | 0518 |  |  |
| F-603 | Craig-Bampton interface enrichment for frequency accuracy near half the lowest omitted fixed-interface frequency | done | 0532 |  |  |
| F-604 | Press fit of a finite hub on a longer shaft: edge pressure peaks and a bore-cell rule for the fan hub | partial | 0517 |  | The plane-strain clause misses at 8.6e-2 against 2e-2, as derived before the run: the hub and shaft each have zero axial resultant, so the mid-length pressure follows the free-ended closed form (2.1e-3). Open for the maintainer: restate clause (a1) against the free-ended form, which would make it done. |
| F-605 | Case-file key and output for the broadband fatigue life of a stress component | todo |  |  |  |
| F-606 | Active-set record of the Newton driver on a load and unload solve | done | 0521 |  |  |
| F-607 | Energy-momentum step for hyperelastic materials (the discrete gradient of Gonzalez) | done | 0523, 0971 |  |  |
| F-608 | Total Lagrangian contact with a lifted contactor: convexified tangent on a refused pivot | done | 0607 |  |  |
| F-609 | Pseudo-modes in the viscoelastic own-frequency iteration | done | 0529 |  |  |
| F-610 | Hinged cylindrical roof limit load against a published reference | done | 0716 |  |  |
| F-611 | Energy-momentum step with F-425's hyperelastic materials | done | 0544 |  |  |
| F-612 | Accuracy indicator and fallback of the perturbation Schur Ritz error of the sector split modes | partial | 0535 |  | The cost clause misses: 0.83 of the dense path against the limit 0.5, because the modes needing the dense value (54 of 96) are most of the work of the doubled indices. The accuracy clause is met (6.3e-3). |
| F-613 | A nodal temperature field against time on the nonlinear paths, with thermal strain | done | 0534, 0926 |  |  |
| F-614 | A non-equilibrium quadratic displacement test for the error-estimate samples of an opted Hex8 | done | 0530 |  |  |
| F-615 | The supernodal factorisation in the linear contact driver | done | 0533 |  |  |
| F-616 | Case-file keys for superelements and interface enrichment | done | 0785 |  |  |
| F-617 | A thermal predictor for the attempts of the nonlinear paths with a temperature field | done | 0539 |  |  |
| F-618 | The factor choice for the total Lagrangian contact body | partial | 0542 |  | The speed clause misses: median ratio 0.355 of the present time against the limit 1/3 (pair ratios 0.283, 0.419, 0.353), measured while other agents loaded the machine. Mutation M3 is argued equivalent (maintainer's call). Follow-up F-624. |
| F-619 | Direct harmonic base motion and reference response on the transformation path | done | 0565 |  |  |
| F-620 | Hyperelastic materials on the nonlinear transient Method step and the linear paths | partial | 0555 |  | Known misses: modes of the BBar cantilever at K/G = 1e4 (modal solver does not reach 1e-10) and two-material damped modes matched by position (2.0). Two of eleven mutations caught only after post-run set-up. Beam2 and shells, remaining linear checks and pre-stressed state remain follow-ups (F-644, F-645, F-646). |
| F-621 | Case-file key for hyperelastic materials | done | 0864 |  |  |
| F-622 | Full Hex8 locking control of the inflated hyperelastic sphere with a converging set-up | done | 0557, 0877 |  |  |
| F-623 | Mortar contactor for quadratic faces | partial | 0551 |  | Known misses: the contact radius of HS20 and HS10 (0.21 and 4.9 against 0.15, from oscillating nodal multipliers) and the Hertz problem on the total Lagrangian body (singular tangent at the first iteration). Follow-ups F-638 and F-639. Default and case-file key are the maintainer's call. |
| F-624 | Cached dissection order and symbolic analysis of the Newton driver's supernodal factor | done | 0566, 0980 |  |  |
| F-625 | Case-file key for the Beam2 warping unknown, with geometric_terms (NEEDS THE USER: schema golden) | todo |  |  |  |
| F-626 | Warping unknown on the static solve, modes and pre-stressed modes | done | 0548 |  |  |
| F-627 | Monosymmetric thin-walled sections for the warping element | done | 0553 |  |  |
| F-628 | Shells in the cyclic constraint | done | 0556 |  |  |
| F-629 | Six-unknown nodes in the smoothed-aggregation CG | done | 0552 |  |  |
| F-630 | Shells on the linear dynamic paths | done | 0798 |  |  |
| F-631 | Residual reference of the Newton driver in free vibration | done | 0603 |  |  |
| F-632 | Domain integral on a front with varying J, and mode separation | done | 0605 |  |  |
| F-633 | Shell3 pressure load exact for the uniform membrane state on irregular curved meshes | done | 0567, 0856 |  |  |
| F-634 | Shell documentation note on pressure-loaded thin curved shells on unstructured meshes | done | 0562 |  |  |
| F-635 | Warping unknown on the harmonic and transient paths | done | 0574, 0907 |  |  |
| F-636 | Bore-zone witness for the finite-strain growth of the B-bar creep cylinder | done | 0563 |  |  |
| F-637 | Pressure drift of the F-bar Hex8 under creep at finite strain | partial | 0568 |  | Control J4 (J variant against the library law within 1e-5 at p/100) missed at 1.30e-4: the laws differ at first order in strain. An opt-in J-based volumetric creep law (F-658) is not built and needs the user (material schema golden). |
| F-638 | Pressure recovery of the mortar contactor | done | 0571 |  |  |
| F-639 | Curvature-free fallback of the total Lagrangian contact body | done | 0570 |  |  |
| F-640 | Existing smoothed-aggregation CG takes structures (retire N2 refusal tests; NEEDS THE USER) | todo |  |  |  |
| F-641 | Smoothed aggregation for thin plates and shells | done | 0572 |  |  |
| F-642 | Buckling eigensolver on sign-asymmetric spectra | done | 0559 |  |  |
| F-643 | Load height and non-uniform moment for monosymmetric warping beams | done | 0582 |  |  |
| F-644 | Hyperelastic linear paths: near-incompressible modes, order-free damped modes on two materials, multi-material sites under mutation | done | 0581 |  |  |
| F-645 | Hyperelastic materials on Beam2, Shell4 and Shell3 on the linear paths | done | 0584 |  |  |
| F-646 | Linear paths about a pre-stressed hyperelastic state | done | 0586 |  |  |
| F-647 | Shells on the rotating cyclic paths and the full rotor | done | 0561, 0857 |  |  |
| F-648 | Shells with interpolated cyclic boundaries and nodes on the axis | partial | 0575 |  | A genuine 2:3 non-matching boundary with the low side finer misses: 4.2e-2 against 2e-2, from a soft mode local to the one-sided interface. Not covered: mortar on shell edges, a two-sided edge tie (F-662), and the rotating paths and full_rotor with these boundaries. |
| F-649 | Arc-length continuation with a follower load direction | done | 0576 |  |  |
| F-650 | Buckling eigensolver when the subspace holds fewer positive Ritz values than asked | done | 0564 |  |  |
| F-651 | Arrhenius creep factor: non-positive temperature control and the nonlinear transient integrator | done | 0578 |  |  |
| F-652 | Case-file keys for the follower load, continuation and unsymmetric tangent (NEEDS THE USER: schema golden) | todo |  |  |  |
| F-653 | Flutter of follower loads: the unsymmetric eigenproblem (Beck's column) | done | 0580, 0975 |  |  |
| F-654 | Independent whirl reference for spinning shells | done | 0569, 0908, 0909 |  |  |
| F-655 | Heavy record of ADR 0566 on a quiet machine (lead run) | done | 0979 |  |  |
| F-656 | Curvature shell pressure on a non-quadric shell | done | 0579, 0974 |  |  |
| F-657 | Whirl of a spinning annular disc of shells (rotary block of the shell Coriolis matrix) | done | 0573 |  |  |
| F-658 | Opt-in J-based volumetric part of the creep law on the F-bar Hex8 (NEEDS THE USER: material schema golden) | todo |  |  |  |
| F-659 | Vertex-patch smoother on a mesh sequence of thin plates (robustness of the ADR 0572 smoother in h/t) | done | 0577 |  |  |
| F-660 | Case-file key for the structural smoothed aggregation with the vertex-patch smoother | todo |  |  |  |
| F-661 | Pre-stress on the warping harmonic path | done | 0585 |  |  |
| F-662 | Two-sided shell edge ties for non-matching cyclic boundaries | done | 0583 |  |  |
| F-663 | Distributed loads at a height on warping beams (a consistent load-height term (1/2) int q (r . e) phi^2 dx on the Hermite twist) | done | 0588 |  |  |
| F-664 | Backward-error residual of the pencil eigensolver | done | 0587 |  |  |
| F-665 | Beam2 tangential follower tip force and a linear pre-stress flutter path | done | 0589 |  |  |
| F-666 | Hyperelastic structural elements on the other linear paths and by default | done | 0593, 0746, 0847 |  |  |
| F-667 | Pre-stress on the warping transient path | done | 0591 |  |  |
| F-668 | Negative-pivot count of the pre-stressed warping harmonic solve | done | 0592 |  |  |
| F-669 | Buckling and harmonic response about a nonlinear hyperelastic state | done | 0590 |  |  |
| F-670 | Load height on the pre-stressed warping modes and harmonic path | done | 0594 |  |  |
| F-671 | Contributions about a nonlinear state on the buckling and direct harmonic paths | done | 0596, 0878 |  |  |
| F-672 | Beam2 elements in the cyclic constraint | done | 0595, 0744, 0799 |  |  |
| F-673 | Load height on the pre-stressed modes of a monosymmetric warping beam | partial | 0597 |  | Known miss: the unloaded frequency against the coupled Timoshenko closed form is 5.2e-4 against the limit 1e-4, from an O(l^2) error of the element mass for an offset section; a consistent offset mass (ADR 0597 Q1, open, changes existing results) is F-678. Not covered: harmonic and transient paths, upward load, other supports, warping inertia, case-file key. |
| F-674 | Full_rotor and the expansion of a cyclic sector with Beam2 | done | 0601 |  |  |
| F-675 | Rotating paths on a cyclic sector of beams | done | 0598, 0858 |  |  |
| F-676 | Flutter about a nonlinear state with the full contribution tangent | done | 0600 |  |  |
| F-677 | State dependence of contribution tangents about a nonlinear state, a blind 3-D check | done | 0599 |  |  |
| F-678 | Consistent mass of warping sections with a shear-centre offset | todo |  |  |  |
| F-679 | An independent whirl reference for spinning beams | done | 0602 |  |  |
| F-680 | The centrifugal pre-stress of a free cyclic sector | done | 0606, 0899 |  |  |
| F-681 | The inertia-term residual reference on the energy-momentum step | done | 0609, 0930 |  |  |
| F-682 | Interaction integral on curved crack fronts | partial | 0610 |  | Known miss: the coarse-ellipse K against K of the coarse-mesh J is 2.29e-2 against 2e-2. Not covered: K_III at mirror-plane stations (end-face term), closed fronts, mixed-mode elliptical cracks, non-planar fronts, a case-file key (F-689). |
| F-683 | The free-sector pre-stress on solid and shell sectors, and its scope without stress stiffening | done | 0611, 0855 |  |  |
| F-684 | Line search on the other total Lagrangian contact cases | done | 0615 |  |  |
| F-685 | Hourglass stability of the incompatible-modes Hex8 at finite strain in compression | partial | 0614 |  | The stabilisation was not reproduced from a specific published paper (idea cited from memory, derived form; open question). Mutation dropping the stabilisation energy from nl_transient strain energy was not caught (caught later by F-693). Not covered: other materials and Poisson ratios, confined compression, a case-file key. |
| F-686 | The free-sector pre-stress on tetrahedral, layered-shell and orthotropic sectors | done | 0633 |  |  |
| F-687 | Through-thickness temperature gradient on Shell3 and Layup shells | done | 0626, 0897 |  |  |
| F-688 | Case-file key for the shell temperature gradient | todo |  |  |  |
| F-689 | Interaction integral on closed curved fronts and mirror-plane stations | done | 0618 |  |  |
| F-690 | Early acceptance at the rounding bound of the Newton residual (a stagnation test) | partial | 0619 |  | Opt-in only; on by default is open (F-694) and would change S3 step 50 and NC1b, a maintainer decision. The at-the-defaults clause was measured with the opt-in on; S3 total is 102 of 118 iterations, the literal half (59) unreachable. Mutations MS3, MS5, MS6 not caught. Not covered: energy-momentum and discrete-gradient loops, static driver. |
| F-691 | A negative control of the energy-momentum inertia-term reference off rest | done | 0625 |  |  |
| F-693 | The stabilised incompatible-modes Hex8 beyond the F-685 set-up | done | 0628 |  |  |
| F-694 | The stagnation acceptance of ADR 0619 on by default | todo |  |  |  |
| F-695 | Hole criterion of the error density on a plate graded uniformly along the hole | partial | 0627 |  | Missed: the tenth of largest eta_e/\|K\|^{1/2} holds only 28 of the 48 hole-edge elements, because on a mesh graded this way the density picks the angle, not the hole edge. The peak stress (+1.41 percent, limit 2) is met. One of seven mutations survives (the tenth as floor(N/10)), as registered. |
| F-696 | Run the heavy effectivity record of ADR 0616 | done |  |  |  |
| F-703 | A deviatoric coefficient for the stabilised incompatible-modes Hex8 near incompressibility | partial | 0630 |  | The deviatoric coefficient misses in confined compression at nu = 0.45 (-2.58 mu) and 0.49 (-70.8 mu) against the positive limit 0.5 mu, and no coefficient without the bulk modulus can cover it (derived in the ADR). Not covered: a current-stress coefficient, tension, shear, free boundaries, other materials. |
| F-708 | The linear-stress coefficient of the stabilised incompatible-modes Hex8 under load | done | 0636, 0900 |  |  |
| F-709 | The torque-free centrifugal load of a layup with a first mass moment | done | 0635 |  |  |
| F-719 | The stabilised incompatible-modes Hex8 (LinearStress) under load on distorted meshes | partial | 0649 |  | Missed: on the 8^3 block at 0.25 h rule L alone cannot be solved (an inverted iterate at the punch edge at 67.5 percent of the load); with F-732's backtracking and line search it passes (7.5 and 2.9 percent). Not covered: other materials, moved boundary nodes, statistics over seeds. |
| F-732 | The inverted iterate of the incompatible-modes Hex8 at the punch edge of a distorted mesh (ADR 0649 DB4) | done | 0655, 0984 |  |  |
| F-739 | The line search with the backtracking of the incompatible-mode update as a registered remedy on distorted meshes (ADR 0655 question 1) | partial | 0658 |  | Missed on two of the three new seeds: rule L with the backtracking fails at 94 and 86 percent of the load (mode iteration stagnates), and the decrease test fails on the same two; the default fails all three. F-740's warm start passes them. Not covered: a trust region, other materials, statistics beyond eleven set-ups. |
| F-740 | A warm start of the incompatible-mode iteration from the committed modes, measured beside a trust region on the mode step, for the seeds of ADR 0658 where the line search with the backtracking fails | partial | 0660 |  | Known miss TR2: the trust-region mode step fails on two seeds and stalls at a nonzero residual (about 99) even at a regular state. Two of nine mutations were not caught. Not covered: the line search with the warm start, the trust region with the warm start, statistics beyond fourteen set-ups. |
| F-742 | The warm start of the incompatible-mode iteration on a history material and on the transient and rotating paths | partial | 0666 |  | The J2 punch reaction of rule L is 16.8 per cent (4^3) and 12.2 per cent (DB4) below F-bar against tolerances of 0.15 and 0.10 (explained later as F-bar's larger discretisation error, but the tolerance is unmet). J2 on the transient path is not covered, since the energy record refuses history. |
| F-747 | Rule L against F-bar with a J2 material on a refined reference | partial | 0678 |  | The elastic positive control could not be read (rule L loses positive definiteness on 16^3 at load factor 0.966), and the Full Hex8 negative control failed (inverted on 16^3, below F-bar on 8^3). The derived J2 tolerance was uninformative because of the punch edge jump. The cause inside F-bar of its edge excess is not covered. |
| F-748 | The creep and viscoelastic readings of the committed modes of the warm start | done | 0668 |  |  |
| F-762 | A J2 punch reference without the edge jump | partial | 0683 |  | The Full Hex8's own limit cannot be told from the reference's: its sequence has order 0.22, outside the registered band, and the bound covers the gap. The smoothed-displacement variant, a 32^3 mesh, a follower pressure and other J2 materials are not covered. |
| F-763 | Rule L loses positive definiteness on the refined neo-Hookean punch block | partial | 0682 |  | The cause is bounded, not identified: the failure is at a Newton iterate (later shown to be the predictor's) from a stable converged state under the punch corner, and why one element goes soft is open. The registered hypothesis of an indefinite converged tangent was missed, and one of six mutations is not caught. |
| F-767 | The failing Newton iterate of rule L at the punch corner | partial | 0688 |  | Neither the line search nor the predictor damping solves the 16^3 block to full load (damping falls back because the lifted iterate inverts element 3959). Two of seven mutations are not caught, and the pencil of one negative control (the plain element at 0.97) did not converge in 300 iterations. |
| F-774 | The corner element of rule L at the punch corner and the equilibrium past the predictor | done | 0694 |  |  |
| F-779 | Where rule L's 16^3 punch path loses stability | done | 0697, 0981, 0983 |  |  |
| F-780 | Driver retry with the indefinite tangent after a refused factor | done | 0719 |  |  |
| F-783 | The bifurcated branch of rule L's 16^3 punch path | partial | 0700 |  | The subcritical path does not reach full load under load control: the trace fell back onto the symmetric solution at 0.964, so the inertia and R/mu along the asymmetric solution to full load are not traced. Two rows were met only after amendments. |
| F-789 | The subcritical branch of rule L's 16^3 punch path past 0.9645 | partial | 0711 |  | The arc-length driver was not used (it could not start from a prescribed-displacement state) and the fold was not reached by this trace, which ended at amplitude 2.165e-4 and load 0.958472. The fold was located only later with the warm start of the modes, at amplitude 2.17e-4. |
| F-796 | The end of the subcritical branch of rule L's 16^3 punch path at amplitude 2.2e-4 | done | 0718 |  |  |
| F-797 | The arc-length driver from a given state under prescribed-displacement loading | partial | 0726 |  | The 16^3 reproduction is incomplete: at 13 further points the bordered reference itself fails in element 3720 (plain local modes), the constraint measure missed its limit on arcs shrunk to 6e-11 (2.6e-6 against 1e-10), and the trace is lost at amplitude 2.058e-4, short of rung 5 and of the fold. |
| F-798 | Hinged cylindrical roof of thickness 6.35 through its snap-back against the published table | todo |  |  |  |
| F-841 | The subcritical branch of rule L's 16^3 punch path past amplitude 1.65e-4 with the warm start of the local modes | done | 0723 |  |  |
| F-842 | The inertia and the retry of the nonlinear driver in the solid case's output | done | 0780, 1270 |  |  |
| F-843 | The fold of rule L's 16^3 punch branch by an extended system with warm-started local modes | done | 0724 |  |  |
| F-844 | The local mode update of the incompatible Hex8 as a default, compared on the ADR 0658 set-ups and on rule L's 16^3 punch branch | done | 0725 |  |  |
| F-845 | The library arc-length driver through rule L's 16^3 fold with warm-started local modes | done | 0728 |  |  |
| F-846 | What switching the default local mode update of the incompatible Hex8 to the warm start would move | done | 0727, 0985, 0986 |  |  |
| F-847 | The element entry points of the incompatible Hex8 given a committed state with the nine modes of the warm start | done | 0729 |  |  |
| F-850 | Four supporting checks that reader trial 1 found weaker than their record says | done | 0778 |  |  |
| F-889 | Case-file keys for the cutoff, the load's residual vector and the load patterns of the reduction | done | 0797 |  |  |
| F-973 | Solid case file: a nonlinear static analysis with load steps, a hyperelastic material and the incompatible-mode formulation | done | 0867, 0870 |  |  |
| F-975 | whirl_stability of the cyclic beam wheel sector converges | done | 0806, 0814 |  |  |
| F-982 | Shells on the linear dynamic paths by default | todo |  |  |  |
| F-983 | The random response and the harmonic stress of shells | partial | 1150 |  | Missing: the H3 row of ADR 1150 (the Shell4 resultant at a time, Re((re + i im) e^{i omega t}), against shell::stresses of the combined displacement) missed 1e-12 with 4.1e-12 (diagnosed: rounding amplified by the cancellation of the thin shell's transverse shear strain; a corrected row under F-983 is ADR 1150 Q3). RandomSolver::new still refuses shells with HarmonicOptions::shells (ADR 1150 Q1), and the random stress of a shell model is refused (Q2). |
| F-1010 | The solid case file: formulation = "bbar" for the elastic material kind | done | 1010, 1066, 1071 |  |  |
| F-1011 | Solid case file: the stress at finite strain in the report and the .vtu of [nonlinear] | done | 1011, 1256 |  |  |
| F-1013 | Dirlik's broadband fatigue formula checked against a published statement that was read | done | 0919 |  |  |
| F-1014 | Case-file key for Arrhenius creep | done | 0922, 0923 |  |  |
| F-1015 | Refusal rows for the models the viscoelastic clone check guards beyond J2 | done | 0913, 0915 |  |  |
| F-1016 | Case-file key for the split Campbell table of a cyclic sector | done | 0920 |  |  |
| F-1017 | Checks that see the loss count and the zero-speed shortcut of a rotating cyclic sector | done | 0914 |  |  |
| F-1018 | Direct harmonic solve with an opted elastic block beside a viscoelastic one | done | 0917, 0918 |  |  |
| F-1019 | Read the sources of the Shell3 MITC3 tying and shear stabilisation | partial | 0921 |  | The 2004 MITC3 paper of Lee and Bathe (or Lee's MIT thesis of 2004, open but refused with 429), the 1993 paper of Lyly, Stenberg and Vihinen and the DSG3 paper of 2000 were not obtained and read (ADR 0921 C1b); the negative control N2 was met only as N2b after amendment 1. |
| F-1020 | Shell3 shear stabilisation factor against the triangle value of Lyly and Stenberg | todo |  |  |  |
| F-1028 | Solid case node sets selected by cylinder, radius band or named surface, beside the box | done | 0949, 1001, 1005 |  |  |
| F-1038 | A material orientation reference for shell and layup blocks | done | 0937, 0940 |  |  |
| F-1039 | Mixed surface and volume Gmsh import into a solid mesh, shells by named group, mid-edge nodes kept | done | 0991, 0993 |  |  |
| F-1040 | Region-restricted shell sections in the solid case file: thickness or layup, orientation reference, per element set | done | 1288 |  |  |
| F-1041 | Ply stresses, failure indices and the layup's centrifugal options in the solid case output | done | 1293 |  |  |
| F-1042 | Six- and fifteen-node wedge elements, so that prism meshes are read; pyramids refused with a located diagnostic | done | 1000, 1060, 1064 |  |  |
| F-1050 | Aerodynamic damping by the energy method for a wall moving in a general mode shape on a deforming mesh | partial | 1265 |  | Every clause of the acceptance met on its registered run; two registered companions of the rotation missed: the fast mesh (5.0e-2 and 7.8e-2 against the discrete form, limit 5e-2) and the added-mass part of two levels at Stokes number 10 (3.08e-2, 3.01e-2, limit 3e-2). Cause: patch_face_forces takes the tangential v/r of the transposed gradient from the owner cell, first order in the wall cell on a curved wall that moves along itself (follow-up). |
| F-1053 | Aeroelastic stability table: aerodynamic-damping Campbell diagram over rpm and wind speed with the zero crossing | todo |  |  |  |
| F-1054 | Stress and strain of a mode scaled to a stated amplitude, alone and with the static centrifugal state | todo |  |  |  |
| F-1061 | Shell4 under a non-uniform temperature independent of the node order | done | 1264, 1268 |  |  |
| F-1068 | Mass, centre of mass and inertia tensor of a solid case's set, and a motion's inertia taken from it | partial | 1028 |  | the flow case has no motion key that takes inertia_from (the library entry rcfd_api::inertia_from is ready; the maintainer chooses between F-1069's [motions] table, a minimal table here, or dynamic_mesh.six_dof, ADR 1028 open question 1); [mass_properties] is not in the feature catalogue (open question 2); a re-run of ADR 1028's checks unamended (rule 13). |
| F-1073 | A speed history on the solid case's transient rotating path: centrifugal, angular-acceleration and Coriolis loads | partial | 1121 |  | Missing: the schema entry of [transient.speed_history] (an additive edit with three digests to re-record, needs the maintainer's approval; the key is read outside the schema until then). Not covered: the centrifugal pre-stress K_sigma and the Euler stiffness term rho alpha a x u; Beam2; the file form for F-1074. |
| F-1074 | The solid case reads a flow run's motion history | todo | 1300 |  |  |
| F-1097 | Build recipes of the solid case's meshes: the box (hex8, tet4, tet10, with mesh_map) and the fan blade | done | 1012, 1017, 1019 |  |  |
| F-1112 | Registry group 4: the solid analyses (static, modal, buckling, prestressed modal, rotating with Coriolis and Campbell, cyclic, harmonic, transient, random vibration, fatigue, nonlinear, radiated sound, reduction and superelements) | done | 0965 |  |  |
| F-1113 | Registry group 5: the solid model data (material kinds, rigid sets, supports, linear constraints, properties, mesh_map, and shells and layups once F-1040 lands) | done | 0966, 0967 |  |  |
| F-1120 | A solid element set excluded from the structural model | partial | 1279 |  | On a Gmsh .msh file of hexahedra the bits are missed (324 of 351 displacement values, 6 of 6 frequencies; relative 1e-13): convert::from_mesh starts the cells at the cut from another corner when the cut is a boundary. The key is read beside the schema, because existing tests pin the solid schema digests, so the schema listing, the Studio and list_features do not show it; the registry entry of the role `excluded` is held for the same reason. |
| F-1121 | A solid region made rigid (infinite stiffness) through the rigid sets of F-403 | done | 1280, 1284 |  |  |
| F-1122 | A solid region that carries load but no stiffness: its mass lumped onto the nodes it shares with deformable regions | done | 1282, 1285, 1287 |  |  |
| F-1134 | Modified Newton for nonlinear structural solves, opt-in | partial | 1100 |  | Missing: S4 at most 0.6 of the base's 1-thread CPU time. ADR 1100's opt-in modified Newton (Felippa NFEM sec. 23.5, m = 6, m' = 3) measured 1.255 (49.39 s against 39.36 s, medians of 5). On the hardening punch block it needs 120 corrections and 4 halvings against the default's 50, saving only 28 % of the factorisations. Accuracy (1.6e-13) and default bits hold. |
| F-1141 | The sources of the discrete-gradient step for hyperelastic materials (Gonzalez; Simo and Tarnow; Holzapfel), read and recorded against ADR 0523 | partial | 0982 |  | The five published sources ADR 0523 and ADR 0514 cite are not read (ADR 0982: closed access, or free at the publisher behind a captcha the agent may not pass); the formulas were compared only with an open paper by other authors (Hesch and Betsch 2007). A person reading Gonzalez 2000, Simo and Taylor 1991, Gonzalez 1996 and Simo and Tarnow 1992, and a registration recording them formula by formula, is missing. |
| F-1142 | Case-file key for the nonlinear transient study and its energy-momentum step (step = energy_momentum under a nonlinear transient study) | done | 1002 |  |  |
| F-1144 | Solid case runs of the nonlinear transient study in rcfd solid and the MCP tool solid_run | done | 1016 |  |  |
| F-1159 | Opt-in CalculiX C3D6 and C3D15 reading into Wedge6 and Wedge15 | done | 1087, 1091 |  |  |
| F-1160 | Solid case key that reads prism meshes through the opt-in wedge entries | done | 1153 |  |  |
| F-1210 | Fan rotor demonstration: the response below resonance against the modal amplification | todo |  |  |  |
| F-1211 | Solid transient speed history: the centrifugal pre-stress and the Euler stiffness term | todo | 1296 |  |  |
| F-1213 | The random stress of shells by their resultants | todo |  |  |  |
| F-1246 | Wall stress of a curved wall moving along itself: the transposed-gradient term from the wall velocity (opt-in) | todo | 1305 |  |  |
| F-1254 | Stress stiffening of a rigid region: the geometric stiffness of the loads a rigid set carries | todo |  |  |  |
| F-1255 | [transient] of the solid case with rigid sets: the start vector of the right length | todo |  |  |  |
| F-1256 | A plain static solid case whose materials meet: the nodal stress per material | todo |  |  |  |

<!-- generated by tools/gen_roadmap_pages.py: end -->
