# ADR 1624: F-1499 registration: port-flow reports in the case file on any mesh

Status: **REGISTERED 2026-12-27, written before any code of F-1499 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: the lead's message (candidate E5 of [ADR 1220](1220-engine-milestone-scoping-record.md)); there is no brief file. Rules: `docs/process/agent-rules.md`, version 10. Base: origin/main 22f532716.

Size (agent): done; 0; 0; 1; 700000

**Scope.** The first message asked for the generator `valve_axisym` as well. The lead took that half out on 2026-12-27, before this record: "it should be working off flexible meshes rather than using mesh builders which we should be removing completely" (the maintainer). So there is no mesh generator here, no new mesh family and no example case that needs one. The reports read patches and cell zones by name and do not know where the mesh comes from.

## What was read

The library `crates/rcfd-post/src/port_flow.rs` and its record [ADR 1222](1222-engine-e2-registration-port-flow-metrics.md), which cites and quotes the sources of the formulas: Thobois et al. 2005 (CERFACS TR/CFD/05/92), Eq. 1; Theodorakakos 2024 (Computation 12(7):138), Eq. 1; Danciu et al. (arXiv:2502.16356), Eq. 1 and 2. I did not read the papers again. In `rcfd-api`: the report code of `sim.rs`, the schema, the checks of the boundary conditions, `mesh_transform.rs`; the tests of `swirl_max` (F-1203).

## Design

**D1. Four report types**: `discharge_coefficient`, `flow_coefficient`, `tumble_ratio`, `swirl_ratio`. In the enumeration they stand before `swirl_max`, because a test of F-1203 states that `swirl_max` is the last one. All four have no unit.

**D2. One optional table** `[reports.<n>.port_flow]`. A case without it keeps its text and hash (ADR 0155). `patch` of the report names the patch that the flow goes through. The keys:

| Key | Types | Meaning |
|---|---|---|
| `form` | discharge | `compressible` (Thobois Eq. 1) or `incompressible` (Theodorakakos Eq. 1); must be named |
| `reference_area` | discharge, flow | m2. Discharge, compressible: the area on the inner seat diameter. Discharge, incompressible: the orifice area between valve and seat. Flow: the inner seat area |
| `flow` | discharge, flow | `out` (default, the sign convention of `mass_flow`) or `in`: which way the flow is to go through the patch |
| `upstream_pressure`, `downstream_pressure` | discharge, flow | Pa, absolute; upstream stagnation pressure for the compressible form |
| `upstream_temperature`, `gas_constant`, `gamma` | discharge, compressible | upstream stagnation temperature and the gas |
| `density` | flow; discharge, incompressible | kg/m3 of the reference state |
| `axis`, `centre` | tumble, swirl | axis and a point on it |
| `reference_speed` | tumble, swirl | rad/s, of the crankshaft; its sign counts |
| `zone` | tumble, swirl | cell zone; empty means every cell |

The default of every key without a named default is "not set", and a report that needs it is refused. Nothing is taken from the boundary conditions or from `physics`. The pressures are absolute also in a constant-density run, where the boundary values are kinematic and only the difference counts: zero can then mean "not set".

**D3. The numbers.** The mass flow is that of the report `mass_flow`, `Q = mdot / density`. The densities of tumble and swirl are the cell densities (`physics.rho` in a constant-density run). The coefficients come from the library functions. `rotation_ratio` gets an additive sibling, `rotation_ratio_cells`, that sums over named cells; `rotation_ratio` calls it with all cells in their order.

**D4. Refused before the run, at the path of the key:**

- a key of the table that is needed and not set, or set and not used by the type; the table on another report type;
- `reference_area`, a pressure, `density` not positive; `gamma` not above 1; downstream pressure not below upstream;
- the compressible form below the critical ratio `(2/(gamma+1))^(gamma/(gamma-1))`: the flow is choked, and Eq. 1 would divide by a reference flow that falls as the pressure falls. The ratio is the maximum of the isentropic mass flux, `d/dx [x^(2/gamma) - x^((gamma+1)/gamma)] = 0`;
- the compressible form in a constant-density run; in one, a `density` that is not `physics.rho`;
- an `axis` or `centre` without three numbers, an axis of length zero, `reference_speed` zero;
- a multiphase run (`multiphase.enabled`), whose fluxes have no single density;
- with the mesh: a patch or zone it lacks; a patch that carries no flow (periodic, empty, a wall with velocity zero, a moving, sheared or slipping wall, a symmetry plane, a closed condition of the compressible solver); cells of a solid in the sum; a rotationally periodic sector with an axis that is not the axis of the sector, because the missing sectors then do not repeat the sum.

**D5. While it runs.** A flow through the patch against `flow`, or none at all, makes the report an error that says so and names the key; the run and its other reports go on, as for every report that cannot be evaluated. The start of a run can pass through such a state, so it is not refused before.

**D6.** A turned mesh (`mesh.transform`) turns neither `axis` nor `centre`. The existing warning MT101 names them, as it does for a moment.

## Checks

`crates/rcfd-api/tests/port_flow_reports_f1499.rs`, unless named. Mesh P is a narrow duct that opens into a wide one, 3D, with patches `inlet`, `outlet`, `walls` and cell zones `port` and `cylinder`, built by plain library calls and written to a mesh file that the case names. Mesh G is an existing file made by Gmsh in the tests of `rcfd-io` (`calculix_every_face_hex8.msh`).

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| R1 | P, constant density, after 5 iterations: discharge (incompressible) and flow coefficient, at the inlet with `flow = "in"` and at the outlet, against the library fed with the flux that the test sums itself | relative `<= 1e-12` | the acceptance; [tolerances.md](../process/tolerances.md), same discrete problem by two routes | 1e-15 | 1000 | code verification |
| R2 | P, density-based compressible solver, after 5 steps: discharge in both forms | `<= 1e-12` | as R1 | 1e-15 | 1000 | code verification |
| R3 | P, ideal gas with the pressure-based solver, after 5 iterations: discharge in both forms, swirl | `<= 1e-12` | as R1 | 1e-15 | 1000 | code verification |
| R4 | P, runs of R1 and R2: tumble and swirl over all cells against `rotation_ratio`, and over the zone `cylinder` against a sum written in the test | `<= 1e-12` | as R1 | 1e-15 | 1000 | code verification |
| R5 | rigid rotation at 3 rad/s about the axis, reference speed 2: the ratio is 1.5, over all cells and over the zone; about an axis normal to it the ratio is not | `<= 1e-12`; differs by `> 0.1` | exact for the discrete sums; the negative control by its size | 1e-15; 1.5 | 1000; 15 | code verification |
| R6 | G, read from its file: R1 for the discharge and the flow coefficient, and the swirl over its zone | `<= 1e-12` | as R1 | 1e-15 | 1000 | code verification |
| E1 | every refusal of D4 names its path, and each case without the fault is accepted | exact | the acceptance | as stated | exact | code verification |
| E2 | D5: flow against the key gives an error that names `port_flow.flow`; the other reports of the case have their values | exact | D5 | as stated | exact | code verification |
| K1 | a report without the table has no `port_flow` in its data; `case_hashes_w48u`, `baseline_hashes` and the other existing tests pass unedited | exact | rule 3 | equal | exact | unchanged default output |
| K2 | the reports change no bit of velocity, pressure and flux of the runs of R1 | equal | rule 3 | equal | exact | unchanged default output |
| S1 | through the service that the assistant tools call: the keys are set with `settings.set`, the run is made, `reports.get` gives the numbers of R1 | equal | the acceptance | equal | exact | code verification |

**Mutation**, committed: `Q` is the mass flow without the division by the density; R1 must fail. Planned beside it and left to the checks above by reading: the zone ignored (R4), the pressures exchanged (every coefficient is an error).

**Decision rule.** Done, for the narrowed scope, if every row holds and the mutation is caught. A miss is reported and the item is partial.

**Not covered.** No measured case: whether a computed coefficient agrees with a flow bench is not shown here. No shipped example: of the imported meshes in the repository none is like a port, and the lead ruled out one that needs a builder. The pressures are numbers that the user names, not reports of the same run. Nothing checks that the axis of a tumble is normal to the cylinder, or that the gas of the reference state is that of the run. The densities of the density-based solver's boundary flux are those of the adjacent cells, as in `mass_flow`. Mean values over a crank angle.

## Addendum 1: state at the opening of the pull request (2026-12-27), without results

The code, the tests of the table, the committed mutation patch and the section "Port-flow reports" of `docs/case-schema.md` stand. **No check of the table has run yet**: tests do not run on the machine of the work, so the pull request makes the first run. On the machine: `cargo clippy --all-targets -D warnings` of `rcfd-post` and `rcfd-api`, `cargo check --tests` of the three crates that use them, `rustfmt --check`, and `git apply --check` of the patch, all clean.

No existing test, golden or patch is edited. The Studio inventory gets 13 rows and four values of the report types (additive, approved in advance).

One thing of the table is wider than planned: E1 also refuses a report without `patch`.

Size (agent), actual so far: open until the run; 0; 0; 1; about 900000.

The brief is filed now, from the lead's two messages: `docs/adr/briefs/f1499-port-flow-reports.md` ([the brief](briefs/f1499-port-flow-reports.md)). The registration above says that there is none.

## Open questions for the maintainer

1. Whether an example of a port flow is to be shipped once there is an imported mesh for it. (a) Yes, as its own item with a mesh made outside of the builders. (b) No. I recommend (a); it is the follow-up below. Nothing here waits for the answer.

## For the lead: roadmap entries

These hold only if the checks of the pull request are green.

Status: done, for the scope as narrowed by the lead.

> ADR 1624, 2026-12-27, done: the report types discharge_coefficient (compressible and incompressible form), flow_coefficient, tumble_ratio and swirl_ratio run from a case file on a mesh of any source, by named patches and cell zones, equal to the library to 1e-12; every reference value is named by the user, and a set-up without a meaning is refused by name before the run. No mesh generator and no shipped example (the lead's word of that day). Not shown: agreement with a measured port.

> Follow-up: An example of a port flow on an imported mesh. Deps: F-1499. Acceptance: A small mesh file of a port with a valve at a fixed lift, made outside of the mesh builders and with a licence that allows it in the repository, and a case file on it with the four port-flow reports. The case is offered to the assistant tools, runs in under two minutes, and says that it is a demonstration and not a validation. The limits are set by its registration.

## Amendment 1 (2026-12-27), registered before the code it asks for: any opening, any rotation

Written by Claude Opus 5.6 (`claude-opus-5-6`). No check of this record had a known result when this was written. Nothing of F-1499 is on main, so no key has to live on.

**Why.** The maintainer's word of 2026-12-27: rcfd gets only general features; what is built with it is an example project. The formulas above are general. The names and texts were those of one application.

**What changes.**

- D1: the types `tumble_ratio` and `swirl_ratio` are one formula and become one type, `angular_momentum`. There are three types: `discharge_coefficient`, `flow_coefficient`, `angular_momentum`. They still stand before `swirl_max`.
- D2: the table `port_flow` becomes two. `[reports.<n>.opening]` has the keys of the two coefficients, with the same names and rules, for a flow through any opening: an orifice, a nozzle, a valve, a grille. `reference_area` is the area that the user refers the flow to. `discharge_coefficient` and `flow_coefficient` with `form = "incompressible"` are the same quotient; they differ in the area that is meant, the narrowest one of the opening and that of its connection.
- `[reports.<n>.angular_momentum]` has `axis` and `centre`, both needed, and `reference_speed` [rad/s], which may be left out.
- D3: `angular_momentum` is `L = sum m_c ((x_c - centre) x u_c) . axis`, the moment of momentum of the cells about the axis, in kg m^2/s, with `m_c` density times volume and `axis` of length one. With a `reference_speed` that is not zero the value is `L / (I reference_speed)` with `I = sum m_c |r_perp|^2`: the ratio to a body with the same mass distribution that turns at that speed. It has no unit. The library function `rotation_ratio` keeps its name and its bits; the sum moves to a function beside it.
- D4: `reference_speed = 0` is no longer refused; it means that no ratio is asked for. The key `zone` goes. The cells of the sum are named by the table `region` of [ADR 1690](1690-f1605-registration-reports-over-a-part-of-the-volume.md); without it every cell counts.
- D6 names `axis` in its new table.
- The module is `crates/rcfd-api/src/opening.rs`, the test `crates/rcfd-api/tests/opening_reports_f1499.rs`. Mesh P has the cell zones `narrow` and `wide`.

**What changes in the checks.** Limits stay.

| Id | Now |
|---|---|
| R3, R4, R6 | the ratio over all cells against `rotation_ratio`, and over a zone against a sum written in the test; also `L` without a reference speed against the sum of the test |
| R5 | the ratio is 1.5 as before; new: `L` over all cells is `3 I`, with `I` summed in the test, `<= 1e-12` |
| E1 | without the row for `reference_speed = 0`; the rows for `zone` go to ADR 1690 |

**Not covered**, added: the ratio compares with a body that turns as a whole. Two counter-rotating halves give zero.

## Roadmap entry after amendment 1

It replaces the entry above.

> ADR 1624, done: the report types discharge_coefficient (compressible and incompressible form), flow_coefficient and angular_momentum (the moment of momentum of the gas about a given axis, or its ratio to a body turning at a given speed) run from a case file on a mesh of any source, equal to the library to 1e-12; every reference value is named by the user, and a set-up without a meaning is refused by name before the run. Not shown: agreement with a measured opening.

The follow-up above is withdrawn: an example of one application belongs to an example project.

## Addendum 2: state after amendment 1 (2026-12-27), without results

The code, the test, its mutation patch and the pages follow amendment 1. The first run of the pull request had not finished the test of this record when the work went on, so **no check of the table has a known result**. The Studio inventory gets the rows of the new tables instead of the 13 of addendum 1, still only added ones. The comments of `crates/rcfd-post/src/port_flow.rs` lose the words of one application; its public functions and their existing test stay.

## Amendment 2 (2026-12-27): the flow of R3 did not exist; registered before the corrected test runs

R3 failed in the first run of the pull request: after 5 iterations the mass flow through the outlet was -2.6e22 kg/s, and the report refused it. The report was right. The case text had no viscosity, so the default for air (1.8e-5 Pa s) applied on cells of 1 cm at 45 m/s: a cell Reynolds number of about 3e4 behind a sudden widening with slip walls. `rcfd run` without the reports shows the flow run away from the second iteration on and end with values that are not finite, also from an axial start, from rest, with lower relaxation factors, with a fixed inlet velocity and with `mode = "low_mach"`. The straight duct of the same cells keeps its mass flow, and the constant-density solver with the same viscosity stays bounded on mesh P but does not settle. The present tests of `fluid.density = "ideal_gas"` with this algorithm use a smooth nozzle.

The corrected set-up of R3 has `viscosity = 0.03` in `[fluid]` (cell Reynolds number about 20) and a limit of 1000 iterations. The program converges to its default targets of 1e-6 in 101 iterations. The test now runs to the end of the run and asserts, before it reads a report, that the run converged and that the mass flows of the two openings agree to 1e-6. The quantities of R3 and their limit of 1e-12 stay. This change is made in the test itself, on the word of the lead, since the file is new and its old set-up tested nothing.

The other cases of this record were run on with the same program: the constant-density case converges in 96 iterations, the one of R5 in 96, the bar of R6 in at most 21, and the density-based case stays bounded to 0.1 s. These rows compare a report with a sum over the same state, for which 5 iterations are enough.
