# ADR 1220: An engine milestone, starting from port flow (scoping record)

Status: RECORDED 2026-12-16, a scoping record. It registers no check. It states what exists for simulating a small
four-stroke spark-ignition engine, checked against the code at origin/main 5e699d995, splits the work into stages that
each stand on their own, starting from steady port flow, and lists candidate roadmap items E1 to E27. The lead gives
them F-numbers when it applies them. Each item's own registration fixes its limits before any code.

Written by a scoping agent of the lead (Claude Opus 5.5, `claude-opus-5-5`) on the branch `engine-milestone-scoping`
at origin/main 5e699d995. It read the code with `git grep` and by reading the sources; it built and ran nothing. Three
read-only web agents (Claude Opus 5.5) read the public data sources named in "Public data". Their findings are below
with the URLs they fetched. They wrote nothing into the repository. ADR numbers 1221 to 1229 are kept for the stage-1
parts.

## The maintainer's request

The maintainer (2026-12-16): "if we wanted to use this library to simulate optimising air flow, particle scattering of
petrol from real mechanical parts, valve movement of a 4 stroke engine with realistic injectors, fluid motion (pressure
in the inlet and outlet is realistic) to create a highly economical and reliable but fun engine for a small car how
close are we to doing that". After the lead's answer: "scope the engine milestone starting from port flow".

## What exists, checked

Every statement below was read at 5e699d995. "Case file" means the block is reachable from a case file through
`rcfd-api`. "Library" means it is reachable only from Rust code and tests.

| Block | Code | Test that shows it (file, test) | Reachable |
| --- | --- | --- | --- |
| Density-based compressible solver (F-060) | `crates/rcfd-fv/src/compressible.rs:1-8`: **inviscid Euler**, MUSCL, Riemann fluxes, SSP-RK | `crates/rcfd-fv/tests/validation_sod.rs`, `b0_independent_exact_solver_reproduces_marzouk_table_2` | case file (`solver.algorithm = "compressible"`) |
| Pressure-based variable-density solver (F-061) | `crates/rcfd-fv/src/varden.rs:1-15`, steady SIMPLE/SIMPLEC and transient PIMPLE (ADR 0009), `DensityMode::Compressible` and `LowMach` | `crates/rcfd-api/tests/variable_density.rs`, `subsonic_nozzle_runs_from_a_case_file` | case file (`fluid.density = "ideal_gas"`) |
| Compressible boundaries (F-062, partial) | `crates/rcfd-fv/src/compressible.rs:20-55` (total inlet, pressure outlet, partially non-reflecting, far field, impedance) | `crates/rcfd-fv/tests/compressible_bc.rs`, `c_total_pressure_inlet_reproduces_the_isentropic_nozzle`; the non-reflecting miss `b_non_reflecting_sigma_002_known_miss` | case file |
| Dynamic mesh, rigid and smoothing (F-063) | `crates/rcfd-api/src/dynmesh.rs:255-340` | `crates/rcfd-api/tests/dynamic_mesh.rs`, `t2_piston_through_the_tree` | case file |
| Layering (F-230, F-257) | `crates/rcfd-mesh/src/layering.rs:1-9`: one moving x plane per stack, planar layers | `crates/rcfd-fv/tests/layering_w38c.rs`, `piston_layering_isentrope_and_conservation`; `crates/rcfd-fv/tests/layering_f257.rs`, `p_prism_layers_on_the_adr0090_piston` | case file only on `mesh.generator = "box_3d"` with the piston at `xmax` (`dynmesh.rs:618-633`) |
| Tetrahedral local remeshing (F-247) | `crates/rcfd-mesh/src/remesh.rs:1-11`: axis-aligned planar boundaries, one target size, first-order remap | `crates/rcfd-fv/tests/remesh_f247.rs`, `p_tetrahedral_piston_with_local_remeshing` | library; F-305's case-tree wiring is on its branch (ADR 1165: R-Q missed, 0.1404 against 0.2) |
| Compressible ALE (F-258, F-259) | `crates/rcfd-api/src/comp.rs:467` (`advance_moving`) | `crates/rcfd-api/tests/layering_ale_f259.rs`, `a1_layered_piston_isentrope_at_full_compression` | case file, Euler only |
| Incompressible RANS: SST, k-epsilon, SA (F-041 to F-043, partial) | `crates/rcfd-turb/src/sst.rs`, `crates/rcfd-api/src/turb.rs:103` | `crates/rcfd-api/tests/naca0012_sst_f043.rs`; F-043's gap lists the backward-facing-step miss | case file, steady and transient on a fixed mesh |
| Mesh import | `crates/rcfd-api/src/schema.rs:277` (Gmsh `.msh`, Fluent, OpenFOAM polyMesh) | existing import tests of `crates/rcfd-io` | case file |
| Swept all-hex meshes (F-235) | `crates/rcfd-mesh/src/sweep.rs:330-383` (`Path::Revolve`, any quad base) | the `pipe_sweep` generator's tests | library; only `pipe_sweep` in the case tree |
| Tetrahedra from a closed surface (F-132, partial) | `crates/rcfd-mesh/src/tetmesh.rs:1-7` | `crates/rcfd-fv/tests/remesh_f247.rs` uses it | library; F-132's gap: no boundary layers on a tet mesh, no case-level STL meshing |
| Prism inflation (F-108, partial) | `crates/rcfd-mesh/src/inflate.rs:1-12` (shell only, not merged into a volume mesh) | F-108's ADR tests | library |
| Lagrangian particles, droplets (F-056, F-128, F-245, F-323, F-326) | `crates/rcfd-particles/src/{tracker,evaporation,breakup,film}.rs` | `crates/rcfd-particles/tests/evaporation_f245.rs`, `ev1_droplet_at_its_wet_bulb_follows_the_d2_law`; `crates/rcfd-api/tests/droplet_feedback_f326.rs`, `c4_pimple_closed_box_a3` | case file, **incompressible constant-property solvers only** (`particles.rs:1066-1070`), **not on a moving mesh** (`sim.rs:2754-2757`) |
| Wall film (F-253) | `crates/rcfd-particles/src/film.rs` | `crates/rcfd-api/tests/wall_film_f253.rs`, `c2b_c3b_tree_equals_library_and_meets_the_nusselt_thickness` | case file |
| Species and chemistry (F-054, F-129) | `crates/rcfd-api/src/chemistry.rs:1-14` | `crates/rcfd-api/tests/chemistry.rs` | case file, **constant-density solver only** |
| 0D reactors (F-112, partial) | `crates/rcfd-reactor/src/reactors.rs`, `equil.rs` | `crates/rcfd-reactor/tests/reactor.rs`, `r4_isothermal_cv_relaxes_to_equilibrium` | library |
| Thermal NO (F-222) | `crates/rcfd-reactor/src/pollutants.rs:1` (extended Zeldovich, post-processing on given fields) | its unit tests | library |
| Conjugate heat transfer (F-051) | `crates/rcfd-fv/src/cht.rs` | `crates/rcfd-fv/tests/cht.rs`, `b2_interface_flux_continuity` | case file |
| Immersed solids (F-219, F-308, partial) | `crates/rcfd-fv/src/immersed.rs:79-100` (analytic cylinder, sphere, cuboid), `immersed_motion.rs:1-15` (harmonic translation) | `crates/rcfd-fv/tests/immersed_solid_f219.rs`, `a1_a2_two_d_one_drag_and_lift_on_m3`; `crates/rcfd-fv/tests/immersed_moving_f308.rs`, `t5_solid_cells_hold_the_rigid_velocity_and_the_negative_control_does_not` | library only, incompressible SIMPLE/PIMPLE, first order (F-219 gap: Couette order 1.02 against 1.5) |
| Overset (F-134, partial) | `crates/rcfd-fv/src/overset.rs:1-9`: incompressible PISO, one rigid component over a static background | `crates/rcfd-fv/tests/overset_f134.rs`, `u_uniform_flow_through_a_moving_rotating_component` | library; F-312 (case tree) is todo; ADR 1164 (F-369, its branch) did not name the cause of the coupling error |
| Cell-field transfer between meshes (F-115) | `crates/rcfd-post/src/remap.rs:1-4` | its tests | library |
| Parametric studies, optimisers (F-095, F-249) | `crates/rcfd-api/src/study.rs` | `crates/rcfd-cli/tests/study_w20c.rs`, `s3_resume_skips_exactly_completed_points`; `crates/rcfd-api/tests/f249_moo.rs`, `mo1f_nsga2_on_fon_meets_the_analytic_front` | case file and MCP |
| Adjoint (F-137, partial) | `crates/rcfd-api/src/design` | `crates/rcfd-api/tests/adjoint_duct.rs`, `duct_adjoint_matches_fd` | library; laminar, at most 4000 states (F-137 gap) |

### Where "done" blocks do not compose

1. **The compressible solvers carry no turbulence.** The density-based solver solves the Euler equations. The case
   check refuses any turbulence model, "inviscid Euler equations" (`crates/rcfd-api/src/comp.rs:97-103`). The
   variable-density solver refuses one too, "laminar steady variable-density flow only"
   (`crates/rcfd-api/src/vd.rs:283-291`). The message says steady, but `vd.rs:229` also accepts the transient
   `pimple`.
2. **Species live in the constant-density solver only.** `vd.rs:302` refuses scalars and species, and
   `chemistry.rs:5` names the constant-density flow. ADR 1200 (on the branch `ctl-f054-f129-combustion`) says the
   same and proposes a variable-density RANS with mixture fraction (its F-1209 proposal).
3. **A moving mesh is either incompressible and laminar, or compressible and inviscid.** With piso or pimple,
   `dynmesh.rs:537-542` refuses a turbulence model and the energy equation. The variable-density solver needs the
   energy equation (`vd.rs:277-281`), so it cannot run on a moving mesh. On any moving mesh, `dynmesh.rs:554-566`
   refuses scalars, species and particles. A turbulent compressible flow on a moving mesh does not exist in any form.
4. **Particles need constant fluid properties.** They are refused with either compressible solver
   (`particles.rs:1066-1070`) and on a moving mesh (`sim.rs:2754-2757`). Evaporation uses the constant gas properties of
   `physics` (`particles.rs:321`). F-252 (spray penetration, todo) names exactly this: it "needs a variable-density
   carrier with energy, a vapour species and two-way mass and energy exchange".
5. **Layering is a box.** The case tree layers only `box_3d` along x, with the piston at `xmax` (`dynmesh.rs:618-633`).
   The library's `ExtrudedStack` stacks prisms over any planar section (`layering.rs:7-8`), so a circular bore can be
   built in the library but not from a case file. There is no valve layering.
6. **No engine metrics.** There is no discharge-coefficient, flow-coefficient, swirl or tumble report. The report types
   are those of `schema.rs:1291-1310`. `force`, `moment` and `force_coefficient` are refused with the compressible
   solver (`comp.rs:181-192`).
7. **No 3D port mesh from geometry inside rcfd.** A tet mesh of an STL can be built, but there are no wall layers on it
   (F-132 and F-108 gaps). A port with a resolved boundary layer must come from an imported Gmsh file, or be swept,
   which works only for axisymmetric shapes.

### The lead's claims against the code

- Confirmed: no closing valve. Overset is incompressible, in the library only, and its coupling error is unexplained
  (ADR 1164, partial). ADR 1200's finding on species and the laminar variable-density solver also holds.
- The code contradicts or sharpens these:
  - **"Compressible solvers F-060/F-061" understates the gap.** F-060 is inviscid, so it has no wall friction and no
    viscous separation at the valve seat.
  - **"Cold flow with a moving piston and no valves" is reachable today only as laminar incompressible or inviscid
    compressible flow in a box** (point 3 and point 5). A turbulent cold flow in a round bore is not.
  - **"Spray in a fixed chamber against public data" is not reachable sooner.** It needs the variable-density carrier
    of point 4 first (F-252's own acceptance text).
  - **"Particles F-056 ... done" hides that F-056 is partial** (no cyclone case). The droplet chain is done only in the
    constant-property solvers.
  - **F-305 is not "in progress" in the sense of nearly done.** Its branch records a quality miss (ADR 1165, R-Q
    0.1404 against 0.2), and its remeshing is limited to axis-aligned boxes (`remesh.rs:11`).
- Reachable as claimed: steady port flow at fixed lift, with incompressible SST on a fixed, imported or swept mesh.
  The metrics are missing, and SST is partial (F-043).

## Public data

Three web agents read the sources below on 2026-12-16. Firecrawl had no credits, so they used WebFetch and WebSearch.
Pages they could not fetch are named as such. Nothing here is from recall. No data file is fetched or committed by
this record.

| Data set | URLs fetched | What it holds | Licence or terms as stated at the source | Terms read? |
| --- | --- | --- | --- | --- |
| Thobois et al., valve in a sudden expansion (steady, axisymmetric) | `https://cerfacs.fr/~cfdbib/repository/TR_CFD_05_92.pdf`; `https://arxiv.org/html/2503.14977` (first 100k characters) | Axisymmetric valve, expansion ratio 3.5. LDA axial mean and rms 20 mm below the head (Graftieaux 2001), a static-pressure profile, one measured Cd of 0.163 with a loss of 1910 Pa. Cd defined by the compressible orifice form on the inner-seat area (report, Eq. 1, p. 2). The lift is not stated in the report. The operating points disagree: the report gives N2, Re 30 000 and 0.015 kg/s; the arXiv paper gives D_v 40 mm, R 60 mm, 0.055 kg/s and Re 37 500. Data in figures only, no files, no CAD | arXiv paper: CC BY 4.0. CERFACS report: no terms found | arXiv yes; report: none stated |
| Darmstadt engine flow bench (steady, real 4-valve head) | `https://tudatalib.ulb.tu-darmstadt.de/server/api/core/items/2082d0a2-3bff-4416-9287-b4acedc0f3e7` and its bundle and README; B2FIND records for tudatalib/3770 (CAD of the bench), 3773 (pressure, temperature, mass flow), 3774 (velocity) | PIV mean and standard deviation in two planes at one fixed lift of 9.21 mm, 50/75/100 % mass flow, and moving-valve cases. Bench CAD. No Cd or tumble values | "CC-BY-NC-4.0" (record 1114, `dc.rights.license`). Records 3770 to 3774: "Creative Commons Attribution-NonCommercial 4.0 International; info:eu-repo/semantics/restrictedAccess" | yes, metadata. Landing pages were blocked by bot protection |
| Darmstadt optical engine, motored (ERCOFTAC AC2-10) | `https://www.kbwiki.ercoftac.org/w/index.php/Test_Data_AC2-10`; B2FIND tudatalib/2306; OAI tudatalib/2134.2 (SG engine CAD) | PIV in the tumble plane at many crank angles, 800/1500/2500 rpm, motored. Pressures as figures. "Data is available on request" | Wiki footer: "reuse with attribution (ERCOFTAC KB Licence); AI/ML-training & TDM reserved". TUdatalib records: CC BY-NC 4.0, restricted access | yes |
| Sandia/Michigan TCC-III | DataCite API, `https://api.datacite.org/dois?query=titles.title:*TCC*%20AND%20publisher:*Michigan*` (DOIs 10.7302/z2ms3qp3, z2h41pcd, z2cc0xnp, z2hq3x4s); `https://eng.ox.ac.uk/tpsrg/research/enginebench/` | Motored (40 and 90 kPa MAP, 800 and 1300 rpm) and fired (propane, 40 kPa, 1300 rpm) PIV in 4 planes, cylinder and port pressures, "optical engine geometry details for simulation setups". Near-wall flow and heat flux. A "CFD Input Dataset" (STL/IGES, valve lifts) known only from a search snippet. No steady-bench data | CC BY 4.0 (three sets), CC0 1.0 (near-wall set), from the DataCite rights fields | yes, metadata. Deep Blue pages returned 403 |
| Morse, Whitelaw and Yianneskis 1979 (piston-cylinder, LDA) | `https://kbwiki.ercoftac.org/w/index.php?title=Compression_of_vortex_in_cavity` (setup only) | Axisymmetric, 75 mm bore, central fixed valve, 200 rpm, no compression. The paper (J. Fluids Eng. 101) is paywalled | none found | no data source found |
| IMFT compression rig (ERCOFTAC UFR 4-13) | `https://kbwiki.ercoftac.org/w/index.php?title=UFR_4-13_Test_Case` | Square cylinder with a guillotine intake channel, compressed and uncompressed cases, PIV, LDV, pressure. Data on a CD-ROM with no stated route | wiki footer only | no |
| ECN Spray A | `https://ecn.sandia.gov/diesel-spray-combustion/target-condition/spray-ab/`; `https://ecn.sandia.gov/workshop/ECN5/ECN5_Topic3_Guidelines.pdf`; `https://ecn.sandia.gov/data/bkldaal1liquid/`; `https://ecn.sandia.gov/legal-disclaimer/` | 900 K, 22.8 kg/m3, 150 MPa, n-dodecane at 363 K, 0.090 mm nozzle, 1.5 ms. Liquid length as Mie/DBI over time (example page: mean 10.0 mm over 0.5 to 1.4 ms), schlieren vapour penetration. Nozzle tomography STL published. Non-evaporating AisoTi (300 K) is defined, but no file was found | **No licence found.** Legal disclaimer read: "provided "as is" and without any warranty"; nothing on redistribution | yes |
| ECN Spray G | `https://ecn.sandia.gov/gasoline-spray-combustion/target-condition/spray-g-operating-condition/`; the mesh-and-geometry page; `https://ecn.sandia.gov/data/sandia-spray-g-data/` | 573 K, 3.5 kg/m3, 20 MPa iso-octane, 8-hole injector. Liquid and vapour penetration, CT liquid volume fraction, rate of injection, PDI droplet sizes at 15 mm, PIV. Geometry STL published | No licence found. Geometry page: "we encourage use of these meshes/geometries for open scientific exchange"; asks users to notify Lyle Pickett. Data page: "Please cite: J Hwang et al." | yes |

Not read:
- the Welch et al. 2023 paper (Exp. Fluids 64:91; Crossref lists CC BY 4.0) in full text, so it gave no Cd;
- the TCC-III CFD Input Dataset itself;
- the Morse paper;
- Hiroyasu–Arai (SAE 900475) and Naber–Siebers (SAE 960034), which are paywalled. No penetration correlation is
  cited here;
- the ERCOFTAC classic-collection case index (connection refused);
- a Portuguese thesis with Cd against lift (`core.ac.uk`, HTTP 403).

No public source found gives measured Cd against valve lift together with a downloadable geometry.

Precedent for data with no stated licence: the maintainer's answer to ADR 1200 question 3. Commit a fetch script and
a manifest entry (URL, size, SHA-256, the page read, and "no terms found") but no data file. A test that needs the data
skips when the file is absent.

## The stages

Each stage gives a usable result on its own. Stage 1 stays first. Stages 3 to 8 are reordered from the lead's list:
spray in a fixed chamber (4a) needs the variable-density carrier, which stage 3 also needs, so the carrier comes first.
The closing valve (5) is placed after the moving cylinder because it is the riskiest stage and nothing before it
depends on it.

Cost estimates use ADR 1096's measured L3 case: 10^6 hexahedra, laminar SIMPLE, about 3 s per iteration on one thread
(9 s for 3 iterations, ADR 1096 results table), with 4 threads no faster than 1.2x (ADR 1096, "16 threads give at most
1.23x"). RANS SST is taken as 1.5 times that (two more equations). Estimates are rounded and not measured.

### Stage 1: steady port flow on fixed geometry at fixed valve lifts

Produces Cd and Cf at each lift, the pressure loss and, for 3D ports, the tumble and swirl ratios. It is a design
answer on its own: a port that flows better at the same lift raises volumetric efficiency.

- **E1** Valve-flow reference reading (docs only; deps none). Acceptance: every dimension, the lift, the operating
  point and the measured Cd of the Thobois/Graftieaux axisymmetric valve, recorded with page and equation from the
  CERFACS report and arXiv 2503.14977. The conflict of operating points is resolved by a located statement, or
  recorded as unresolved. A tumble-ratio definition is read from a public source. Gap: the lift is not known.
- **E2** Port-flow metrics in `rcfd-post` (deps F-095). Acceptance: Cd by the compressible orifice form (Thobois
  report, Eq. 1) and Cf/Cd by the incompressible form (Theodorakakos 2024, Eq. 1, MDPI Computation 12(7):138, CC BY).
  Tumble and swirl ratio about a given axis from cell fields. Each is checked against its closed form on manufactured
  fields (solid-body rotation, uniform flow) to 1e-12 relative. Gap: no such report exists.
- **E3** Axisymmetric valve-port mesh generator in `rcfd-mesh` (deps F-235). A quad base of the valve, seat, stem and
  cylinder is revolved into a sector with a rotationally cyclic pair, at a given lift. Acceptance: the volume equals
  the analytic volume of the revolved region to 1e-10 relative, and the largest non-orthogonality is at most 70 deg,
  the ADR 0112 limit. Gap: sweeps exist only for pipes and annuli.
- **E4** Steady axisymmetric valve flow against Thobois/Graftieaux (deps E1, E2, E3, F-043). Acceptance: Cd within a
  band that the E4 registration fixes from E1's sources, and the LDA axial mean velocity 20 mm below the head within
  a band fixed the same way. Gap: no validated internal flow through a valve. Run: a 5-degree sector of about 5e4 to
  1e5 cells, 3000 SST iterations at about 4.5 microseconds per cell and iteration, about 12 to 25 minutes per lift.
  It is a heavy ignored record, with a fast test of 2000 cells on the same code path.
- **E5** Case-tree wiring of E2 and E3 (deps E2, E3). Acceptance: `mesh.generator = "valve_axisym"` and report types
  `discharge_coefficient`, `tumble_ratio` and `swirl_ratio` run from a case file and equal the library to 1e-12. The
  schema golden gets additive rows; the Studio inventory rows wait for the maintainer. Gap: library only.
- **E6** 3D port flow at fixed lifts on an imported mesh (deps E2, E5, F-043). Acceptance: Darmstadt flow bench PIV
  (tudatalib/3774) mean velocity in the valve plane within a band registered from the data's standard deviation, at
  9.21 mm lift. Blocked by question 3 (licence and access). Run: about 2e6 cells, 3000 iterations, about 4.5 s per
  iteration, about 4 hours.

Maintainer decisions: question 1 (first geometry) and question 3 (non-commercial data).

### Stage 2: intake optimisation

- **E7** A lift sweep and a seat-angle and seat-width study over E3/E5 with the F-095 runner and NSGA-II of F-249
  (deps E5, F-249). Acceptance: the integrated mean Cd over a published lift curve (from E1's source or TCC-III's) is
  computed from the sweep, and the Pareto set of Cd against seat width is verified by re-running two of its points
  cold to 1e-8 relative. Gap: no engine objective in the design loop. Run: about 10 lifts times 15 minutes for each
  design, so 2.5 hours per design on the axisymmetric case. A 20-design study needs about 2 days, which is the lead's
  to schedule.
- **E8** Turbulent (frozen-eddy-viscosity) adjoint of Cd on the axisymmetric valve (deps E4, F-137). Acceptance: the
  sensitivity to three seat parameters matches central finite differences within 5 percent, F-137's own limit. Gap:
  F-137 is laminar with at most 4000 states. A frozen eddy viscosity is a known approximation, and the registration
  must state it.

Data: none beyond stage 1. Optimised Cd is only as good as E4's validation.

### Stage 3: the variable-density carrier, then cold flow in a closed cylinder with a moving piston

- **E9** RANS (SST) in the variable-density solver on a fixed mesh (deps F-061, F-043). Acceptance: the heated pipe or
  flat-plate case of F-043 at Mach below 0.3 reproduces the incompressible SST result within 1 percent. Then a heated
  channel against a public correlation registered by the item. Gap: `vd.rs:291`.
- **E10** The variable-density solver on a moving mesh, with layering on a swept circular stack, in the case tree
  (deps E9, F-257, F-259). Acceptance: the ADR 0090 closed piston gives p V^gamma within 2e-2 (F-230's limit) on a
  round bore, with mass conserved to 1e-12 per event. Gap: `dynmesh.rs:537-542`, `618-633`.
- **E11** TCC-III motored compression and expansion after intake-valve closing (deps E10). The valve is closed, the
  initial field is uniform, and the geometry comes from the TCC-III data set. Acceptance: cylinder pressure from
  closing to opening within a band registered from the TCC-III cycle-to-cycle spread. Gap: no engine geometry. Data:
  CC BY 4.0, so a fetch script and a manifest are enough. Run: about 3e5 cells, about 1500 steps of 0.25 deg CA with
  about 10 inner iterations, roughly 3e5 x 4.5e-6 x 1.5e4, about 6 hours. This is a long run.

Maintainer decision: question 2 (which solver carries turbulence and species).

### Stage 4: spray, in a fixed chamber and then in the moving cylinder

- **E12** Particles and droplet exchange in the variable-density solver (deps E9, F-326). Acceptance: the closed-box
  conservation checks of F-326 (gas plus liquid mass, momentum and energy to 1e-10) hold with ideal-gas density.
  Gap: `particles.rs:1066`.
- **E13** = F-252, already on the roadmap. ECN Spray A liquid length (about 10 mm, quasi-steady) and vapour
  penetration within the ensemble uncertainty column of the data file (deps E12). F-252's own limit is 10 percent; its
  registration states which applies. Data: no licence stated, so a fetch at test time and a skip when the file is
  absent. Run: a 3D chamber of about 5e5 cells and 2 ms at 1 microsecond steps, so 2000 steps and about 1 to 3 hours.
- **E14** Particles on a moving mesh (deps E12, E10). Acceptance: parcels in a uniform flow on a layered piston mesh
  keep their exact trajectories to 1e-10 through layer events, and none is lost. Gap: `sim.rs:2754`.
- **E15** Spray G in the moving cylinder, a qualitative check only until a public in-cylinder spray measurement is
  found (deps E13, E14, E11). The acceptance is handed to its registration.

Splash (F-284, todo) and film evaporation follow F-253. They are needed for wall wetting, not for a first spray.

### Stage 5: valve motion and the valve that closes

- **E16** A moving valve by mesh replacement at events with a minimum-lift closure (deps E3, E10, F-115). See long
  pole A. Acceptance: on the axisymmetric valve with a prescribed lift curve, the mass in the domain is conserved
  through each replacement to 1e-10 relative, and the quasi-steady Cd at mid-lift matches E4's steady value within a
  band registered from E4.
- **E17** A full motored cycle of TCC-III with moving valves (deps E16, E11, E20). Acceptance: the PIV mean velocity in
  the published planes at the published crank angles, within the measured spread. Run: several days, the lead's call.

### Stage 6: manifold wave dynamics and realistic inlet and outlet pressure

- **E18** The F-062 non-reflecting outlet fixed (deps F-062). Acceptance: the existing check of a reflection of at
  most 0.05 is met by a new registration. The miss stays recorded.
- **E19** A 1D gas-exchange pipe-network library (finite-volume Euler in ducts with junctions, plenums and orifice
  valves) (deps F-060). Acceptance: the Sod tube against the exact solution (Marzouk Table 2, as
  `validation_sod.rs`), and the quarter-wave resonance of a closed-open pipe against c/(4L) within 1 percent.
- **E20** 1D–3D coupling at a port boundary (deps E18, E19). Acceptance: a pulse passing through the coupled 1D-3D-1D
  duct equals the all-1D result within 2 percent in amplitude. Then the TCC-III port pressure traces, which the data
  holds as time series, are used as boundary inputs for E17.

### Stage 7: turbulent compressible combustion, ignition, knock

See long pole B.

- **E21** Species and heat release in the solver chosen by question 2 (deps E9, F-054). Acceptance: a closed adiabatic
  vessel reaches the HP or UV equilibrium of `rcfd-reactor` (`equil.rs`) within 1e-6 relative in final temperature.
- **E22** A premixed progress-variable model with a turbulent flame-speed closure in a closed vessel (deps E21, F-129).
  Acceptance: the final pressure equals the 0D constant-volume adiabatic result to 1 percent. The flame speed in a 1D
  tube equals the model's closed form within 2 percent.
- **E23** Spark ignition kernel and a knock integral from 0D ignition delays (deps E22, F-112). Acceptance: the
  ignition-delay integral equals the 0D reactor's delay at constant state to 1e-6. Validation against published
  ignition delays waits for F-112's open clause.
- **E24** TCC-III fired cycle, propane (deps E22, E23, E11). Acceptance: the cylinder pressure trace and the peak
  pressure crank angle within the measured cycle-to-cycle band. Run: days.

### Stage 8: heat transfer to parts, emissions, durability

- **E25** Wall heat flux in the moving cylinder against the TCC-III near-wall heat flux (CC0) (deps E11, F-051).
- **E26** Thermal NO on the E24 fields with `pollutants.rs` (deps E24, F-222). Acceptance: the post-processing equals
  its closed form to 1e-10. A published engine-out NO value is not available from the sources read.
- **E27** One-way thermal and pressure loads from the cycle to a structural model of the piston crown or valve, with
  peak metal temperature and stress (deps E25, F-237). Acceptance handed to its registration. A durability life needs
  material fatigue data, which is a maintainer question.

## Long pole A: the valve that closes (question 4)

| Option | What it takes in rcfd | For | Against |
| --- | --- | --- | --- |
| (a) Overset | `overset.rs` is incompressible PISO with one rigid component, in the library only. F-312 (case tree) is todo. ADR 1164 did not find the cause of the coupling error | Arbitrary motion, one mesh per part | No compressible or turbulent form. At closing the gap must hold at least a few donor cells, so a true closure is not reached. The error is not understood |
| (b) Immersed boundary | `immersed.rs`: analytic cylinder, sphere and cuboid, incompressible, first order (F-219 gap), library only. Moving form F-308 | Closing is natural: the cells in the seat become solid | First order at the wall where Cd is decided. Needs an STL or poppet shape and a compressible form. Leakage through a gap of under one cell |
| (c) Layering with a minimum-lift gap and a blocked interface | `layering.rs` stacks planar layers along x only. A valve-curtain stack and an interface switchable to a wall would be new | Engine practice. Cell quality is kept through the stroke. Exact conservation through events is already shown for the piston | The most new mesh code: annular layering around the valve and a topology switch at closing |
| (d) Mesh replacement at events | A new mesh per lift window from E3's generator (later an imported family), with conservative remap. The F-115 remap exists; F-247's conservative remap of cell totals is shown | Reuses stage 1 directly. Every mesh is a good stage-1 mesh. Closing is a replacement with the curtain faces made walls below a minimum lift | A remap error and a step at each event. Many meshes per cycle. Conservation must be shown |

Recommendation: (d) first (E16), since it builds on E3 and needs no new coupling method. (c) follows if the remap
error of (d) is too large for the cycle's mass balance. (a) and (b) stay research.

## Long pole B: reacting compressible turbulent flow on a moving mesh (question 2)

| Option | Where species and turbulence go | For | Against |
| --- | --- | --- | --- |
| (a) The pressure-based variable-density solver (`varden.rs`) | SST (E9), species and energy (E21), moving mesh (E10), particles (E12) | It works at low Mach, which an engine is (piston and port Mach about 0.05 to 0.3). It is implicit with a large time step. It matches ADR 1200's proposed variable-density RANS | Four extensions to one solver. Transonic valve flow at high lift must be checked |
| (b) The density-based solver (`compressible.rs`) | Viscous fluxes, SST, species | Already on a moving mesh with layering and ALE (F-258, F-259) | Explicit time step set by the speed of sound: at Mach 0.1 about 10 times more steps than the flow needs. No viscous terms yet |
| (c) A new low-Mach engine solver | All of the above | Clean design | Duplicates (a) |

Recommendation: (a). The smallest first target is E21 and E22: a closed vessel with a premixed progress variable and a
flame-speed closure, checked against the 0D equilibrium of `rcfd-reactor`, before any moving mesh.

## The first geometry (question 1)

- (a) The Thobois/Graftieaux axisymmetric valve, built by rcfd's own sweep (E3) from published dimensions. The
  arXiv source is CC BY 4.0. It gives one measured Cd, and LDA in figures only.
- (b) TCC-III. The data are CC BY 4.0. It is a real two-valve engine with motored and fired data, but has no
  steady-bench data, and the geometry set was not read.
- (c) The Darmstadt flow bench and engine. It is the best port-flow data (CAD, bench pressures, PIV), but CC BY-NC
  with restricted access.
- (d) A parametric port and valve of rcfd's own. It is good for optimisation, but there is no measured reference.

Recommendation: (a) for stage 1, then (b) from stage 3 onwards as the reference engine, then (d) for stage 2's
optimisation once E4 has validated the method. (c) is used only if the maintainer accepts non-commercial data.

## What "economical, reliable, fun" means as computed objectives

| Objective | Quantity | First stage |
| --- | --- | --- |
| Breathing | Cd and Cf against lift, mean flow coefficient over the lift curve | 1 (E4), 2 (E7) |
| Charge motion for fast burning | tumble and swirl ratio at closing | 1 (3D: E6), then 3 (E11) |
| Volumetric efficiency, pumping loss | trapped mass, the p-V area of the gas-exchange loop | 5 and 6 (E17, E20) |
| Mixture preparation | liquid length, wall wetting, mixture fraction variance at ignition | 4 (E13, E15) |
| Indicated efficiency (economy) | net indicated work per fuel energy, burn duration | 7 (E24) |
| Knock margin (economy and reliability) | knock integral at the end gas | 7 (E23) |
| Reliability | peak metal temperature, thermal stress | 8 (E25, E27) |
| Emissions | NO, unburnt fuel from wall films | 8 (E26), 4 |
| "Fun" | torque against speed (volumetric efficiency over rpm), throttle response (manifold filling time) | 6 (E20) |

CFD alone cannot settle these: friction, durability life, emissions after the catalyst, real fuel chemistry, and
cycle-to-cycle variation without LES. Absolute efficiency and power within a few percent need a test engine. As with
the fan (`docs/fan-project-breakdown.md`, section 2 point 1), the plan predicts trends and rankings of designs until it
is checked against a measured engine.

## Open questions for the maintainer

1. First geometry: (a) Thobois axisymmetric valve; (b) TCC-III; (c) Darmstadt; (d) rcfd's own parametric port.
   Recommended: (a) for stage 1, (b) from stage 3.
2. Where turbulence and species go: (a) the variable-density pressure-based solver; (b) the density-based solver;
   (c) a new solver. Recommended: (a).
3. Non-commercial data (Darmstadt, CC BY-NC, restricted access): (a) do not use it; (b) use it in data-gated tests
   that fetch at run time, with no file committed; (c) ask the authors for permission. Recommended: (a) for now, with
   E6 left blocked. TCC-III (CC BY 4.0) covers the later stages.
4. The closing valve: (a) overset; (b) immersed boundary; (c) layering with a blocked interface; (d) mesh replacement
   at events. Recommended: (d) first, then (c) if needed.
5. Data with no stated licence (ECN Spray A and G): (a) the ADR 1200 practice, a fetch script and manifest, no data
   file, and tests skip when the file is absent; (b) ask Sandia. Recommended: (a), and the notification the Spray G
   geometry page asks for.
6. Long runs (E7 studies, E11, E13, E17, E24 take hours to days on this machine): (a) the lead schedules them one at a
   time; (b) hosted runners (6-hour job limit); (c) defer. Recommended: (a).
7. Durability life (E27): (a) stop at temperature and stress; (b) add fatigue with public material data.
   Recommended: (a).

## For the lead: roadmap entries

The proposal form of `scripts/roadmap_proposals.py` (form 1) carries a status, a note and follow-ups of one existing
item. It cannot add new items alone, so the candidates are given here as a JSON block, not as a proposal file. The
placeholders E1 to E27 become F-numbers at apply. Items marked READY are stage 1 and have briefs:
`docs/adr/briefs/engine-e1-valve-flow-reference-reading.md` (ADR 1221),
`docs/adr/briefs/engine-e2-port-flow-metrics.md` (ADR 1222),
`docs/adr/briefs/engine-e3-axisymmetric-valve-mesh.md` (ADR 1223) and
`docs/adr/briefs/engine-e4-axisymmetric-valve-steady-flow.md` (ADR 1224). E4 starts when E1 to E3 are merged. E5 is
stage 1 but waits for E2 and E3.

```json
[
 {"key": "E1", "ready": true, "title": "Valve-flow reference: the Thobois/Graftieaux axisymmetric valve, dimensions, lift, operating point and Cd read and located", "deps": [], "acceptance": "Every dimension, the lift, the operating point and the measured Cd of the case recorded with page or equation from the CERFACS report TR/CFD/05/92 and arXiv 2503.14977, the conflict of operating points resolved by a located statement or recorded as unresolved; a tumble-ratio definition read from a public source; no data file committed"},
 {"key": "E2", "ready": true, "title": "Port-flow metrics: discharge and flow coefficients, tumble and swirl ratio", "deps": ["F-095"], "acceptance": "Cd by the compressible orifice form (Thobois report Eq. 1) and Cf/Cd by the incompressible form (Theodorakakos 2024 Eq. 1), tumble and swirl ratio about an axis, each equal to its closed form on manufactured fields to 1e-12 relative"},
 {"key": "E3", "ready": true, "title": "Axisymmetric valve-port mesh generator (revolved sector with a cyclic pair)", "deps": ["F-235"], "acceptance": "Volume equals the analytic volume of the revolved region to 1e-10 relative at three lifts; largest non-orthogonality at most 70 deg (ADR 0112); patches named"},
 {"key": "E4", "ready": true, "title": "Steady axisymmetric valve flow against Thobois/Graftieaux", "deps": ["new:E1", "new:E2", "new:E3", "F-043"], "acceptance": "Cd and the LDA axial mean velocity 20 mm below the head within bands registered from the sources E1 records"},
 {"key": "E5", "title": "Valve generator and port-flow reports in the case tree", "deps": ["new:E2", "new:E3"], "acceptance": "Tree run equals the library to 1e-12; additive schema rows only; Studio inventory rows wait for the maintainer"},
 {"key": "E6", "title": "3D port flow at fixed lift on an imported mesh against the Darmstadt flow bench", "deps": ["new:E2", "new:E5", "F-043"], "acceptance": "PIV mean velocity in the valve plane at 9.21 mm lift within a band from the data's standard deviation; blocked by question 3"},
 {"key": "E7", "title": "Intake study: lift sweep and seat-geometry Pareto set", "deps": ["new:E5", "F-249"], "acceptance": "Mean Cd over a published lift curve; two Pareto points re-run cold to 1e-8 relative"},
 {"key": "E8", "title": "Frozen-eddy-viscosity adjoint of Cd on the axisymmetric valve", "deps": ["new:E4", "F-137"], "acceptance": "Sensitivity to three seat parameters within 5 percent of central finite differences"},
 {"key": "E9", "title": "SST in the variable-density solver", "deps": ["F-061", "F-043"], "acceptance": "Low-Mach heated case equals the incompressible SST result within 1 percent; further limits handed to the registration"},
 {"key": "E10", "title": "Variable-density solver on a moving mesh with layering on a round bore", "deps": ["new:E9", "F-257", "F-259"], "acceptance": "Closed piston p V^gamma within 2e-2 (F-230); mass conserved to 1e-12 per event"},
 {"key": "E11", "title": "TCC-III motored compression and expansion with closed valves", "deps": ["new:E10"], "acceptance": "Cylinder pressure from IVC to EVO within the TCC-III cycle-to-cycle band"},
 {"key": "E12", "title": "Particles and droplet exchange in the variable-density solver", "deps": ["new:E9", "F-326"], "acceptance": "F-326's closed-box conservation to 1e-10 with ideal-gas density"},
 {"key": "E14", "title": "Particles on a moving mesh", "deps": ["new:E12", "new:E10"], "acceptance": "Trajectories exact to 1e-10 through layer events; no parcel lost"},
 {"key": "E15", "title": "Spray G in the moving cylinder", "deps": ["F-252", "new:E14", "new:E11"], "acceptance": "Handed to its registration"},
 {"key": "E16", "title": "Moving and closing valve by mesh replacement at events", "deps": ["new:E3", "new:E10", "F-115"], "acceptance": "Mass conserved through each replacement to 1e-10; mid-lift quasi-steady Cd within a band registered from E4"},
 {"key": "E17", "title": "TCC-III motored cycle with moving valves", "deps": ["new:E16", "new:E11", "new:E20"], "acceptance": "PIV mean velocity in the published planes and crank angles within the measured spread"},
 {"key": "E18", "title": "Non-reflecting outlet that meets F-062's reflection limit", "deps": ["F-062"], "acceptance": "Reflection at most 0.05 in a new registration"},
 {"key": "E19", "title": "1D gas-exchange pipe network", "deps": ["F-060"], "acceptance": "Sod tube against the exact solution; closed-open pipe resonance within 1 percent of c/(4L)"},
 {"key": "E20", "title": "1D-3D coupling at a port", "deps": ["new:E18", "new:E19"], "acceptance": "Pulse through 1D-3D-1D equals all-1D within 2 percent in amplitude"},
 {"key": "E21", "title": "Species and heat release in the variable-density solver", "deps": ["new:E9", "F-054"], "acceptance": "Closed adiabatic vessel reaches rcfd-reactor equilibrium temperature within 1e-6 relative"},
 {"key": "E22", "title": "Premixed progress variable with a flame-speed closure", "deps": ["new:E21", "F-129"], "acceptance": "Closed-vessel final pressure within 1 percent of the 0D constant-volume result; 1D flame speed within 2 percent of the model's closed form"},
 {"key": "E23", "title": "Spark kernel and knock integral", "deps": ["new:E22", "F-112"], "acceptance": "Knock integral equals the 0D delay at constant state to 1e-6"},
 {"key": "E24", "title": "TCC-III fired cycle", "deps": ["new:E22", "new:E23", "new:E11"], "acceptance": "Pressure trace and peak-pressure crank angle within the measured band"},
 {"key": "E25", "title": "In-cylinder wall heat flux against the TCC-III near-wall data", "deps": ["new:E11", "F-051"], "acceptance": "Handed to its registration, from the CC0 near-wall data"},
 {"key": "E26", "title": "Thermal NO on the fired cycle", "deps": ["new:E24", "F-222"], "acceptance": "Equals its closed form to 1e-10"},
 {"key": "E27", "title": "Thermal and pressure loads to a piston or valve structural model", "deps": ["new:E25", "F-237"], "acceptance": "Handed to its registration"}
]
```

E13 is the existing F-252 (spray penetration), with deps to gain `new:E12`. It is not a new item. ADR 1200's proposed
F-1209 (variable-density RANS with mixture fraction) overlaps E9: the lead should merge the two at apply.
