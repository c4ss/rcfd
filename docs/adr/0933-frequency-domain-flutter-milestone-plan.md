# ADR 0933: Frequency-domain flutter of a rotating blade: aerodynamic damping of the rotating modes, the stability table and the stress of the critical mode (scoping plan)

Status: **PROPOSED 2026-11-30 (scoping only).** No code, no test and no check is written or registered here. This plan scopes
new roadmap items. The lead gives them F ids and enters them in `docs/roadmap.json` on main. The machine-readable list is
[docs/roadmap/scope/0933.json](../roadmap/scope/0933.json). Each item gets its own registration, written by its
implementation agent before any code (agent rules, rule 1). Every limit not stated here is fixed in that registration
before the run.

Written by Claude Opus 5.5 (`claude-opus-5-5`) as a background agent of the lead, on the branch
`scope-0933-flutter-frequency` at main `d4770c33`. It follows `docs/process/agent-rules.md`, version 6, in the parts that
apply to a scoping record: rule 4 (sources that were read), rule 6 (open questions) and rule 9 (no roadmap edit).

## Context

The maintainer wants a rotating wind turbine project, CFD plus FEA, that shows how flutter interacts with stress and
strain. The research report `E:/projects/cfd/reports/Flexible mesh import for MCP.md` and its notes
(`research_notes/Flexible mesh import for MCP/wind_turbine_requirements.md`, sections 2 and 5;
`rcfd_current_state.md`, the FEA and coupling sections) set out what the full study needs:

- prestressed modal analysis swept over rpm (a Campbell diagram);
- rotating-frame terms;
- blade-resolved rotating CFD;
- coupling: "one-way loads for stress versus two-way aeroelastic deflection".

The lead recommended a frequency-domain milestone before time-domain two-way flutter, and this plan scopes it. In the
frequency-domain (uncoupled) method:

1. the structural modes are computed over rpm, as rcfd already does;
2. the CFD wall is moved in each mode at a stated amplitude and frequency, and the aerodynamic work per cycle gives the
   aerodynamic damping of the mode;
3. stability is read where the total damping of a mode crosses zero over rpm or wind speed;
4. the stress and strain of the critical mode are reported at a stated amplitude.

The time-domain two-way step comes after it, as one item that depends on the items of this plan and on the existing
coupling items.

## What exists (read for this plan)

- **Rotating modes and Campbell tables.**
  - F-396 (partial, ADR 0403): rotating modes with stress stiffening and spin softening, tracked by modal assurance; engine-order crossings; CSV/JSON table.
  - F-499 (done, ADR 0411) and F-415 (partial, ADR 0472): Coriolis whirl modes and split modes.
  - F-500 (done, ADR 0407): a cyclic sector at a harmonic index.
  - F-555 (done) and F-1016 (done): the split Campbell table of a sector and its case-file key.
  - F-420 (partial): shells and beams in the same tables.
  - Solid case file, `docs/solid-case-file.md`, "Buckling, pre-stressed modes and rotating modes": `[rotating]` (`axis`, `origin`, `speeds`, `modes`, `stress_stiffening`, `spin_softening`, `coriolis`, `campbell = "split"`, `orders`, `table`). A rotating run writes no `.vtu`. A modal run writes only `mode_<k>` displacement arrays. No modal stress or strain is output anywhere (`crates/rcfd-post/src/solid_output.rs` writes stress for static results only).
- **Energy method.** F-421 (partial, [ADR 0446](0446-f421-registration-aerodynamic-damping-energy-method.md)) provides, in `rcfd_post::solid_aerodamp`:
  - `drive_mode` moves the wall of a `cosim::Fluid` in a mode, `q = q0 sin(w t)`, through an `InterfaceMap`.
  - `Harmonic::fit` and `periodic_response` fit the generalised force and refuse it when the cycle-to-cycle change is above a tolerance.
  - The results are the added mass `Q_p/(w^2 q0)`, the damping `-Q_q/(w q0)`, the work per cycle `pi q0 Q_q` and the damping ratio `-W/(2 pi w^2 q0^2 m)`.

  It is checked only on a piston (an axial plug column and a plane channel). ADR 0446 "Limits": no bending wall, no
  transverse wall motion, no rotating passage, one amplitude, no case key or tool.
- **F-421's gap and ADR 0446 questions Q1 to Q3.**
  - The registered Womersley-5 real part missed (8.5e-2). W1, LF and P1 were met only after amendments, and W1c's order companion missed (0.68 against 0.8).
  - Q1 (the PISO step diverges above `nu dt/dy^2` of about 3.5) became F-530 (partial). Q2 (the Symmetry plane's dissipation of tangential flow) became F-531 (partial). Q3 (accept W1c's record) recommended (a).
  - The gap still says "Q1 to Q3 remain open". This plan does not reopen them; question 6 below asks the lead to close them by reference.
  - A consequence for this milestone: the lag of the pairing gives a numerical damping `tan(w dt)/2` times the fluid's share of the modal mass (ADR 0446 Addendum 1, "The lag of the pairing is the damping that the coupled run sees"). It must be removed by the time-step extrapolation, as in ADR 0446 D4, and never read as aerodynamic damping.
- **Interface maps.**
  - F-362 (done, ADR 0263): `InterfaceMap::build` from structure nodes and elements (points, segments, triangles, quadrilaterals) and fluid wall points; the transposed map conserves force, moment and work.
  - F-502 (done, ADR 0412): face refinement on non-matching walls.
  - `docs/cosimulation-protocol.md`, "Limits and gaps": no rotational unknowns of shells or beams, brute-force search, the map built once on the reference configuration, "Tested for a wall moving along its normal with rectangular faces".
- **Fluid participant from a case.** F-444 (partial): the `[cosim]` table (`patch`, `fixed_patches`, smoothing keys) and `cosim_case::fluid_from_case`. It refuses any model other than incompressible laminar flow. `docs/dynamic-mesh.md` line 19: "No turbulence, energy, scalars, particles, sources..." on a moving mesh.
- **Coupled solid and fluid.**
  - F-400 and F-401 (partial): `DynamicSolid` and the piston on an elastic bar.
  - F-404 (todo): a `[solid]` table in the flow case.
  - F-434 (todo): the elastic flag benchmark.
  - F-405 (done): `rcfd solid`, `solid_check`, `solid_run`.
- **Structural flutter.** F-653, F-665 and F-676 deal with follower-load (Beck) flutter: unsymmetric pencils and complex eigenvalues of a structure under follower loads. They are not aerodynamic flutter and are not duplicated here. Their pencil solver is not needed by the energy method.
- **Rotation plus deforming mesh, turbulence on sliding meshes, region-based setup.** These are scoped by ADR 0931 and ADR 0932 on sibling branches. Neither had committed its scope file when this plan was written (both worktrees at `d4770c33`, clean). The `adr0931:` and `adr0932:` keys in the JSON are therefore placeholders, named after the capability. The lead replaces them with the actual keys when he applies the three scopes (question 3).

## Method: the energy method and its sign convention

The method is the one already implemented by ADR 0446 D1. Only what this milestone adds is new here.

- **Motion.** Each structural mode `phi` (mass-normalised, `phi^T M phi = 1`, at the speed `Omega` of the operating point)
  is imposed on the CFD wall as `u(x, t) = q0 phi(x) sin(w t)`, with `w` the mode's frequency at that speed.
  - A complex (whirl) mode of F-499/F-415 is imposed as `q0 (Re phi sin(w t) + Im phi cos(w t))`.
  - On a bladed rotor the blades of harmonic index `k` move with the phase `2 pi k j/N` (blade `j` of `N`). The interblade phase angle is `sigma = 2 pi k/N`, as in Verdon and Usab, NASA CR-3940, Eq. (8).
- **Generalised force.** `Q(t) = sum_i phi_i . f_i(t)`, with `f` the fluid's nodal forces through the transposed map (power-conjugate to `q`; ADR 0263). Fitted on the last periodic cycle as `Q ~ Q_m + Q_p sin(w t) + Q_q cos(w t)`.
- **Work per cycle of the fluid on the structure.** `W = pi q0 Q_q`.
  - **`W < 0` means the fluid takes energy from the mode: stable.**
  - `W > 0` means the fluid feeds the mode: unstable.

  This is the convention of NASA CR-3940, Eq. (12) and the text after it ("if Cw < 0, the airstream removes energy from the
  blade motion and this motion is stable ... if Cw > 0 ... unstable"). It is also ADR 0446's ("`W < 0` is damping").
- **Aerodynamic damping ratio.** `zeta_a = -W/(2 pi w^2 q0^2 m) = -W/(4 pi E)`, positive when stable.
  - `m` is the generalised mass of the mode: 1 for a mass-normalised mode, plus the measured in-phase added mass `Q_p/(w^2 q0)` (ADR 0446 D1).
  - `E = m w^2 q0^2/2` is the energy of the mode.
  - For a pitching section, the dimensionless form is CR-3940's damping coefficient `Xi = -C_w/(pi alpha0^2)`, positive when stable. The registration of the validation item uses that form.
- **Aerodynamic stiffness.** `k_a = -Q_p/q0`, reported together with the frequency it implies, `w_eff^2 = w^2 - Q_p/(m q0)`.
  - The uncoupled method assumes that `w_eff` is close to `w`, so that the mode is not changed by the flow. This holds for a blade in air (light fluid) and fails in water.
  - The driver reports `|w_eff - w|/w`. Above a tolerance registered by the driver's item, a point is flagged as outside the method's validity. The flagged point is kept, and no automatic iteration is done in this milestone.
- **Total damping and onset.**
  - `zeta = zeta_s + zeta_a`. `zeta_s` is the structural damping ratio stated by the user per mode, 0 if not stated, never invented.
  - The **flutter onset** of a mode is the operating parameter (rpm or wind speed) at which `zeta` changes sign from positive to negative between two computed points, located by linear interpolation.
  - The onset is never extrapolated outside the computed range. A range without a sign change is reported as "no crossing in range", with the smallest `zeta` and where it occurs.
- **Linearity.** The method is linear in `q0`. Every operating point is run at one amplitude, and the closure item checks a second amplitude. A stall-induced nonlinearity shows up as a dependence on the amplitude, and the closure item measures it (`zeta_a` per unit amplitude).
- **Stress and strain of the critical mode.** For the mode and operating point of the onset, or any mode and point the user names, the mode's displacement is scaled to a stated amplitude: a modal coordinate, or a largest displacement on a named set. Its strain `B u` and stress `D B u` are recovered as for a static result. Optionally they are superposed on the static centrifugal state at that speed, giving the mean and the alternating stress.
  - The amplitude is the user's statement. A linear frequency-domain method cannot give a limit-cycle amplitude, so the amplitude is never chosen by the code (question 5).

## Items

Phases are phases of this milestone. Phase 1 has no rotation and uses laminar flow on a deforming mesh. Phase 2 needs
rotation and turbulence on a deforming mesh (ADR 0931) and the region layer (ADR 0932). Phase 3 is the time-domain step.
Lines are those of the priority statement of 2026-11-29 at the head of `docs/ROADMAP.md`:

- line 1, structural solver;
- line 4, moving meshes, rotors and coupling;
- line 5, quality, docs and validation (validation cases).

| # | Key | Title (short) | Phase | Line | Size |
|---|---|---|---|---|---|
| 1 | `aerodamp-deforming-wall-modes` | Energy method for a wall moving in a general mode on a deforming mesh | 1 | 1 | M |
| 2 | `mode-shape-wall-transfer` | Mode shapes of a solid-case result mapped to a CFD wall on a non-matching mesh | 1 | 4 | S |
| 3 | `aerodamp-operating-point-driver` | Driver: per mode and operating point, prescribed motion, run, damping and stiffness | 1 | 4 | M |
| 4 | `aeroelastic-stability-table` | Aerodynamic-damping Campbell table and the zero crossing | 1 | 1 | S |
| 5 | `mode-stress-strain-at-amplitude` | Stress and strain of a mode scaled to a stated amplitude, with the static state | 1 | 1 | S |
| 6 | `pitching-section-theodorsen-verification` | Pitching thin section against Theodorsen's closed form (verification) | 1 | 4 | M |
| 7 | `s809-pitch-damping-validation` | S809 pitch damping against the open OSU/NREL data (validation) | 2 | 5 | M |
| 8 | `rotor-blade-frequency-domain-flutter` | Three-bladed rotor: rotating modes, damping table over rpm and wind speed, critical-mode stress | 2 | 4 | M |
| 9 | `flutter-study-case-file-and-mcp` | Flutter study file, `rcfd flutter`, MCP tools | 2 | 4 | S |
| 10 | `time-domain-two-way-blade-flutter` | Two-way time-domain flutter of the blade, checked against the frequency-domain onset | 3 | 4 | M |

Item 1 is (a) of the lead's list, 2 is (b), 3 is (c), 4 is (d), 5 is (e), 6 and 7 are (f), 9 is (g). Item 8 is the
demonstration that the maintainer's project asks for, and item 10 is the time-domain step. Ten items, one more than the
lead expected: (f) is split into a verification and a validation because they have different dependencies and phases.
Merging them would put a turbulence-on-moving-mesh dependency on the closed-form check.

### 1. `aerodamp-deforming-wall-modes`: the energy method for a general wall mode (closes what F-421 lacks for this use)

**Why.** F-421 drives one axial piston face through `ChannelMotion`. A blade mode moves a curved wall transversely and
non-uniformly, and the mesh must follow by smoothing (F-063 smoothing, the `[cosim]` smoothing keys of F-444). F-421 is
not reopened. This item has its own acceptance and so is a new item (rule 13).

**Deps.** F-421, F-063, F-444, F-362, F-530, F-531.

**Acceptance.** Every limit not stated here is registered in the ADR before the run.

- `drive_mode` (or a sibling entry, with `drive_mode` keeping its bits) moves a wall patch of a flow case in a mode shape given per wall point, with the interior moved by the case's smoothing.
- A circular cylinder oscillating transversely in fluid at rest: added mass and damping per length against the closed form of the oscillating cylinder (located in a read source or derived in the registration), within limits registered after the time-step extrapolation of ADR 0446 D4, at two registered Stokes numbers.
- The same cylinder oscillating in rotation about its axis: the torque against its closed form within registered limits.
- A non-uniform mode, the superposition of two registered shapes: the generalised force equals the sum of the parts within a registered limit.
- Two amplitudes in ratio 2: in-phase and quadrature parts per unit amplitude agree within a registered limit.
- A complex shape (real and imaginary parts) gives the work of the two real runs combined, within a registered limit.
- The numerical lag damping of ADR 0446 (`tan(w dt)/2` times the fluid's mass share) is estimated before the run and removed by the extrapolation.
- The tests of `sa_aerodamp` pass unedited, and default results keep their bits.

### 2. `mode-shape-wall-transfer`: mode shapes from the FE result to the CFD wall surfaces

**Why.** The F-362 builders work on given node and element lists. What is missing is the path from a solid case's result
(modal, prestressed, rotating at a speed, Coriolis complex modes) and a named surface set to a named CFD wall patch, with
a report of the map's quality. The map's own checks (rigid motions, conservation) exist (ADR 0263, ADR 0412) and are not
repeated as new acceptance.

**Deps.** F-362, F-502, F-396, F-499, F-403, F-386.

**Acceptance.** Every limit not stated here is registered in the ADR before the run.

- From a solid case file's modal, prestressed-modal or rotating result at a named speed, a named surface set and a flow case's named wall patch, the map is built by F-362 and the mode shapes are mapped to the wall points.
- Rigid translation and rotation reproduced within 1e-12.
- The transposed map conserves the generalised force of any wall force within 1e-12.
- On the twisted strip of F-420 (Hex20, clamped) against a CFD wall of different resolution on the same surface, the generalised force of a uniform pressure through the map equals the FE consistent load projected on the mode within a registered limit, for the projection and the radial-basis map.
- The largest projection distance and the unmapped points are reported, and unmapped points are refused or mapped by the stated F-362 policy.
- Six-node triangle faces of Tet10 are either mapped by their quadratic shape functions or refused with the set name.
- Complex modes map their real and imaginary parts.
- The mapped shapes can be written to a `.vtu` of the wall.
- The solid-case outputs keep their bits.

### 3. `aerodamp-operating-point-driver`: the driver per mode and per operating point

**Deps.** new:`aerodamp-deforming-wall-modes`, new:`mode-shape-wall-transfer`, F-421, F-444.

**Acceptance.** Every limit not stated here is registered in the ADR before the run. For each mode and each operating
point (inflow speed, rotation speed), the driver:

1. converges the flow case's base state at that point;
2. checkpoints the base state, so that every mode restarts from the same bits (checked);
3. prescribes the mapped mode for a registered number of cycles and steps per cycle;
4. returns the added mass, the aerodynamic stiffness `-Q_p/q0`, the damping, the work per cycle (sign of ADR 0933: `W < 0` stable), `zeta_a`, `w_eff` and the cycle-to-cycle change.

The checks of the driver:

- A history that is not periodic within the registered tolerance is refused with the change, as in F-421.
- With a mock fluid whose generalised force has a known linear impedance per mode, every returned quantity is within 1e-10.
- A harmonic index `k` of a bladed wall moves blade `j` with phase `2 pi k j/N`. On the mock, indices 0 and 1 of three blades give the impedances set in the mock within 1e-10.
- A point with `|w_eff - w|/w` above a registered tolerance is flagged.
- The same run twice gives the same bits.

### 4. `aeroelastic-stability-table`: the aerodynamic-damping Campbell diagram and the zero crossing

**Deps.** F-396, F-499, F-500, new:`aerodamp-operating-point-driver`.

**Acceptance.** Every limit not stated here is registered in the ADR before the run.

- The table holds one row per tracked mode and operating point (speed, wind speed):
  - the frequency of F-396/F-499 at the speed, and the harmonic index for a cyclic case;
  - `zeta_s` (stated, else 0), `zeta_a`, `zeta = zeta_s + zeta_a`;
  - `W`, `k_a`, `w_eff`.
- It is written as CSV and JSON beside the Campbell table, whose bytes are unchanged.
- The flutter onset of each mode is the parameter where `zeta` changes sign from positive to negative, found by linear interpolation between computed points. It is reported with the mode, frequency and direction.
- No extrapolation. A mode without a crossing is reported as "no crossing in range" with its smallest `zeta`.
- A synthetic family `zeta(p) = a - b p` gives the crossing `a/b` within 1e-12.
- A mode whose tracking breaks (modal assurance below the F-396 threshold) is refused with the speed.
- A mock fluid that returns the closed-form force of Theodorsen's oscillating section (NACA Report 496, the function `C(k) = F + i G`) on a one-unknown pitch mode gives the onset, which the registration derives from the same closed form, within 1e-6.

### 5. `mode-stress-strain-at-amplitude`: stress and strain of the critical mode

**Deps.** F-383, F-396, F-403, F-386, new:`aeroelastic-stability-table`.

**Acceptance.** Every limit not stated here is registered in the ADR before the run.

- For a named mode of a modal, prestressed-modal or rotating result (at a named speed), scaled to a stated amplitude (a modal coordinate, or a largest displacement on a named set), the strain and the stress (tensor, von Mises, principal values and directions) are written to a `.vtu` and their extremes to the report.
- Energy identity: `(1/2) integral sigma : epsilon dV` equals `(1/2) w^2 a^2` (mass-normalised mode, amplitude `a`) within 1e-10.
- A slender clamped beam (registered slenderness and mesh): the root bending stress of the first bending mode per unit tip displacement equals the Euler-Bernoulli value derived in the registration within a registered limit.
- With the static centrifugal state at the speed, the mean and alternating von Mises stress at the stated amplitude are reported.
- A complex mode gives the amplitude and phase of each stress component.
- Every existing modal, rotating and static output keeps its bits.

### 6. `pitching-section-theodorsen-verification`: a pitching thin section against the closed form

**Deps.** new:`aerodamp-deforming-wall-modes`, new:`aerodamp-operating-point-driver`, F-063.

**Acceptance.** Every limit not stated here is registered in the ADR before the run.

- A thin symmetric section (registered thickness) pitching rigidly at small amplitude about a registered axis in a uniform stream, laminar at a registered Reynolds number, at three registered reduced frequencies.
- After the time-step extrapolation, the amplitude and phase of the first harmonic of lift and moment, and the pitch damping coefficient `Xi = -C_w/(pi alpha0^2)`, match Theodorsen's closed form (NACA Report 496) within limits registered from an estimate of the viscous and thickness effects made before the run. The limits are not looser than 10 percent in amplitude and 5 degrees in phase.
- The sign of `Xi` matches at every frequency.
- Kind: solution verification.

### 7. `s809-pitch-damping-validation`: S809 pitch damping against open measured data

**Deps.** new:`pitching-section-theodorsen-verification`, adr0931:`turbulence-on-moving-mesh`.

**Acceptance.** Every limit not stated here is registered in the ADR before the run. NEEDS THE MAINTAINER'S APPROVAL to
record values derived from the published data in a `docs/reference-data.d` fragment before it starts (question 2).

- The S809 section of the OSU tests (NREL/TP-442-7817; time histories of AoA, Cl, Cdp and Cm in the IRPWind open data set, Zenodo DOI 10.5281/zenodo.1135424, CC BY-SA), clean, Reynolds number 1e6.
- Pitching about the quarter chord at mean 8 degrees and amplitude 5.5 degrees, at 0.6, 1.2 and 1.8 Hz.
- The computed pitch damping coefficient (moment-angle loop work, CR-3940 Eq. (12) form) and the first-harmonic lift amplitude and phase match the values computed from the data files by a script committed with the registration, within limits registered before the run.
- The limits take into account that the unsteady data are not corrected for tunnel walls (NREL/TP-442-7817, p. 8).
- The geometry is taken from the report's Appendix A.
- Kind: validation. The item is not done without a passing validation row.

### 8. `rotor-blade-frequency-domain-flutter`: the demonstration on a rotating three-bladed rotor

**Deps.** new:`aerodamp-operating-point-driver`, new:`aeroelastic-stability-table`, new:`mode-stress-strain-at-amplitude`,
adr0931:`rotating-frame-deforming-mesh`, adr0931:`turbulence-on-moving-mesh`, F-500, F-499.

**Acceptance.** Every limit not stated here is registered in the ADR before the run.

- A three-bladed rotor of a registered open geometry (question 4), solid blades clamped at the root:
  - rotating modes over a registered rpm list;
  - the damping table of item 4 over the rpm list and at least two wind speeds, for the first registered number of modes and harmonic indices 0 and 1;
  - the onset or "no crossing in range" per mode;
  - the stress and strain of the mode with the smallest `zeta` at a stated tip amplitude (item 5).
- Consistency checks:
  - at rpm 0 the driver gives the bits of the non-rotating path;
  - index 0 on a 120-degree sector equals the full rotor within a registered limit;
  - the flagged points of item 3 are listed.
- Kind: demonstration, recorded. No validation claim.

### 9. `flutter-study-case-file-and-mcp`: case file, CLI and MCP exposure

**Deps.** new:`aeroelastic-stability-table`, new:`mode-stress-strain-at-amplitude`, F-405, F-444, adr0932:`region-roles`,
adr0932:`region-mcp-tools`.

**Acceptance.** Every limit not stated here is registered in the ADR before the run.

- A flutter study file names:
  - a solid case and a flow case;
  - the wall pairs, as surface set and wall region by the role layer of ADR 0932;
  - the modes, the operating points, `zeta_s` per mode, the amplitude, the steps per cycle, the cycles and the tolerance;
  - the stress amplitude.
- `rcfd flutter <file>` (with `--check`) writes the table, the stress `.vtu` and the report with the bytes of the library entry.
- MCP tools in ADR 0932's tool surface (check and run, the run as a job of the runner) return the validation result and the JSON report of the same run.
- Unknown keys, missing sets or regions, and a solid case without a modal or rotating analysis are each refused with the key and the line.
- The CLI help and MCP tool-list goldens change only by additive edits (rule 3). Every other golden, the hash tables and the flow and solid cases keep their bytes.

### 10. `time-domain-two-way-blade-flutter`: the time-domain step

**Deps.** F-404, F-444, F-434, F-400, F-401, adr0931:`rotating-frame-deforming-mesh`,
adr0931:`turbulence-on-moving-mesh`, adr0932:`region-roles`, new:`aeroelastic-stability-table`,
new:`rotor-blade-frequency-domain-flutter`.

**Acceptance.** Every limit not stated here is registered in the ADR before the run.

- On the section of item 6 on elastic supports, and on the rotor of item 8 at two operating points registered on either side of the frequency-domain onset:
  - a two-way coupled transient (DynamicSolid and the flow on a deforming mesh) from a registered initial modal displacement;
  - the logarithmic decrement of the critical mode's response has the sign the stability table predicts at both points;
  - its value is within a registered limit of `2 pi zeta`.
- The coupling converges every step to a registered tolerance, with the iteration counts recorded.
- The fluid's work on the interface equals the change of the solid's energy within a registered limit.
- The modal stress amplitude history agrees with item 5 at the measured amplitude within a registered limit.

## Phases and order

- **Phase 1 (lines 1 and 4; no dependency on ADR 0931 or 0932).** Items 1 and 2 can start at once and in parallel. Item 3 needs both. Items 4 and 5 can start on the mock fluid as soon as item 3's interface exists. Item 6 closes the phase with the first flow result.
- **Phase 2.** Items 7 and 8 wait for ADR 0931's rotation plus deforming mesh and turbulence on a moving mesh. Item 9 waits for ADR 0932's region roles and tools.
- **Phase 3.** Item 10, after F-404 and F-434 (both todo) and the phase-2 items.

## Risks

1. **Numerical damping of the pairing.**
   - Size: ADR 0446 measured the lag damping `tan(w dt)/2` times the fluid's share of the modal mass, for example 3.1e-2 at 100 steps per period on the plug column.
   - Why it matters: in air the fluid's mass share is small, but `zeta_a` of an edgewise mode can be of order 1e-3, so the lag term must be estimated and extrapolated away before any sign is read.
   - Mitigation: items 1, 3 and 6 carry the extrapolation.
2. **Turbulence on a deforming mesh.**
   - Size: `docs/dynamic-mesh.md` says a moving mesh has no turbulence. The lead summarised ADR 0931 as rotation plus deforming mesh, and turbulence on sliding meshes. If ADR 0931 does not cover turbulence on a deforming mesh, items 7, 8 and 10 lack a dependency.
   - Mitigation: question 3.
3. **Validity of the uncoupled method.**
   - Size: it assumes that the flow does not change the mode, which holds for a light fluid.
   - Mitigation: item 3 flags points where `w_eff` departs. An automatic frequency update (a p-k style iteration) is left out on purpose.
4. **Nonlinearity near stall.**
   - Size: at the S809's mean of 8 degrees plus 5.5 the section reaches 13.5 degrees, close to the steady maximum lift at 15.2 degrees (NREL/TP-442-7817, Summary), so the response may depend on the amplitude.
   - Mitigation: the validation item registers its limits knowing this, and item 1's amplitude check measures the effect.
5. **Tunnel effects in the validation data.**
   - Size: "the unsteady pressure data were not corrected for any possible effects due to time dependent pitching or solid tunnel walls" (NREL/TP-442-7817, p. 8).
   - Mitigation: item 7's limits must allow for it, and they are fixed before the run.
6. **Cost.**
   - Size: modes x operating points x harmonic indices x cycles x steps on a blade-resolved rotating mesh.
   - Mitigation: item 3 restarts every mode from one converged base state. Item 8 registers small lists; a heavy run is an ignored record with a fast test on the same path (rule 7).
7. **Map limits.**
   - Size: the F-362 builders use a brute-force search and dense radial-basis rows, and have no shell rotations (`docs/cosimulation-protocol.md`, "Limits and gaps").
   - Mitigation: blade meshes of item 8 must stay within what the brute-force search handles. Solid elements only (the solid case file exposes solid elements only).
8. **Placeholder keys.** Wrong `adr0931:`/`adr0932:` keys would leave dangling dependencies. Mitigation: question 3.

## Sources read in this work

| Source | Where read | What is taken |
|---|---|---|
| Verdon, J. M. and Usab, W. J., *Application of a Linearized Unsteady Aerodynamic Analysis to Standard Cascade Configurations*, NASA CR-3940, 1986 | NTRS, `ntrs.nasa.gov/api/citations/19860012034/downloads/19860012034.pdf`, text pp. 8-14 | Eq. (8) (blade motion with interblade phase angle), Eq. (12) and the text after it (work per cycle `C_w`, damping coefficient `Xi`, the sign: `C_w < 0` stable); the first standard configuration (Carta's cascade: stagger 35 degrees, gap/chord 0.75, NACA 65 thickness on a 10-degree arc, torsion about (0.5, 0.115), k 0.072 to 0.603, M 0.17, the inlet-angle ambiguity 27.8 against 24 degrees) |
| Theodorsen, T., *General Theory of Aerodynamic Instability and the Mechanism of Flutter*, NACA Report 496 | NTRS, `ntrs.nasa.gov/api/citations/19930090935/downloads/19930090935.pdf` (scanned; the text layer is poor) | The function `C(k) = F + i G` in Bessel functions, section "Value of the function C(k)" and figure 4, table II. No numbers are taken here; items 4 and 6 derive their closed forms in their registrations from this report |
| Ramsay, R. R., Hoffmann, M. J., Gregorek, G. M., *Effects of Grit Roughness and Pitch Oscillations on the S809 Airfoil*, NREL/TP-442-7817, December 1995 | OSTI, `osti.gov/servlets/purl/205563` (scanned; pages iii to 9 read as images) | Summary (Re 0.75 to 1.4 million, two amplitudes, steady maximum lift 1.03 at 15.2 degrees); Contents (Appendix A coordinates, Appendix C unsteady coefficients); p. 7 (120 scans over three cycles); p. 8 (unsteady data not corrected for tunnel walls); p. 9 (amplitudes 5.5 and 10 degrees, means 8, 14 and 20 degrees, 0.6, 1.2 and 1.8 Hz) |
| Pires, O. et al., *2D Airfoil Unsteady Aerodynamics Open Data Set*, IRPWind 2nd call for joint experiments | Zenodo, `zenodo.org/records/1135424/files/Unsteady-Aerodynamic-ODS_REPORT.pdf` | Section 3.2 (the OSU tests: chord 457 mm, 60 taps, clean cases only in the set, Cl, Cdp and Cm from pressures); section 4 (Zenodo DOI 10.5281/zenodo.1135424, Creative Commons Attribution-ShareAlike, ASCII and netCDF, columns Time, AoA, Flap, Cl, Cdp, Cm) |
| Fransson, T. H. and Verdon, J. M., *Updated report on Standard Configurations ...*, Appendix A2 (status July 1991) | `isuaaat.com/wp-content/uploads/2026/01/a2.pdf` (a print of `rpmturbo.com/testcases/STCF/STCF1to10/a2.htm`) | The file format only (plot type 7: aerodynamic damping coefficient against a parameter). Not the configuration data |
| ISUAAAT "Standard Configuration" page | `isuaaat.com/standard-configuration/` | The list of the eleven configurations and their data links (Box); no licence is stated on the page |
| Repository: ADR 0446, ADR 0324, ADR 0310 (head), `docs/solid-case-file.md`, `docs/cosimulation-protocol.md`, `docs/dynamic-mesh.md` (head), `crates/rcfd-post/src/solid_aerodamp.rs` (signatures), `crates/rcfd-api/src/cosim_case.rs` (signatures), `docs/roadmap.json` (the items named above) | this worktree | What exists, as cited |

**Could not be obtained or not read:**

- the STCF 1 data and description files (Duke Box links; not tried, since Box shared links need a browser session);
- Bölcs and Fransson 1986, EPFL Communication 13 (Infoscience lists it as restricted);
- Carta's original UTRC report (not searched for);
- the Glasgow and NREL data files themselves (not downloaded; only the data set's report was read);
- the S809 coordinates in Appendix A (the pages were not read);
- the closed form of the oscillating cylinder for item 1 (Stokes 1851). It is named from memory as the subject of a check, not as a source: item 1's registration must locate it in a read source or derive it.

Carta, J. Eng. Power 89 (1967), stays cited from memory, as in ADR 0446. No vendor documentation was read or used.

## Open questions for the maintainer

1. **Which open case validates the aerodynamic damping.**
   - Options:
     - (a) the S809 pitch oscillation of the OSU tests from the IRPWind open data set: a wind-turbine section with time histories, CC BY-SA, but it needs turbulence on a moving mesh;
     - (b) Standard Configuration 1 (Carta's low-speed compressor cascade, with interblade phase angle): data on Box links not obtained here, with an inlet-angle ambiguity noted by CR-3940;
     - (c) the Theodorsen verification alone, with no validation.
   - Recommendation: (a), with the verification of item 6 before it. (b) as a later item once its files are obtained.
2. **Recording the S809 values.** The values item 7 compares against (pitch damping and first-harmonic lift per case) are derived from CC BY-SA files.
   - Options:
     - (a) record only the derived numbers in a `docs/reference-data.d` fragment, with the DOI and the committed script that derives them, and keep the data files out of the repository;
     - (b) commit the used data files as well, with their licence;
     - (c) neither (item 7 not started).
   - Recommendation: (a).
   - This needs the maintainer's word: rule 6 does not let an agent take a question on recording published values (as for F-434).
3. **The keys of ADR 0931 and ADR 0932, and turbulence on a deforming mesh.**
   - Options:
     - (a) the lead replaces the placeholders `adr0931:rotating-frame-deforming-mesh`, `adr0931:turbulence-on-moving-mesh`, `adr0932:region-roles` and `adr0932:region-mcp-tools` by the actual keys; if ADR 0931 covers turbulence only on sliding (rigidly moving) meshes, an item "turbulence models on a deforming mesh" is added to ADR 0931's list, not here;
     - (b) add that item to this plan.
   - Recommendation: (a). It keeps one owner per capability, as the lead asked.
4. **Geometry of the demonstration rotor.**
   - Options:
     - (a) a generated blade (the twisted plate of F-420, scaled to a small rotor), with no outside data;
     - (b) the NREL Phase VI blade (public, but its geometry report was not read here);
     - (c) a reference turbine blade from windIO (open, large).
   - Recommendation: (a) for item 8, with (b) as a later item paired with measured Phase VI data.
5. **The amplitude for the stress of the critical mode.**
   - Options:
     - (a) the user states it (a modal coordinate or a largest displacement on a named set), and the report says it is stated, not computed;
     - (b) a limit-cycle amplitude, which needs the time-domain item and nonlinear aerodynamics.
   - Recommendation: (a) in this milestone. Item 10 measures the amplitude in the time domain.
6. **ADR 0446 questions Q1 to Q3** are listed as open in F-421's gap.
   - Options:
     - (a) the lead writes answers in ADR 0446 that close them by reference: Q1 became F-530, Q2 became F-531, Q3 option (a) (accept the record);
     - (b) leave them open.
   - Recommendation: (a). The standing instruction of 2026-11-11 covers Q3, and Q1 and Q2 already have items.
7. **Line of the validation item.**
   - Options:
     - (a) line 5 (validation cases), as listed;
     - (b) line 4 with the rest of the coupling path.
   - Recommendation: (a). Line 5 is where the priority statement puts validation cases, and its budget is not spent by the structural lines.

Questions 1, 3, 4, 5 and 7 change the scope or priority of items. Question 2 needs the maintainer's word on recorded
reference values. None is taken here (rule 6).

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): Q1 (a), S809 pitch damping plus the Theodorsen verification; Q2 (a), record only the derived numbers with the DOI and the deriving script; Q3 (a), the placeholders are set to ADR 0931's sst-on-deforming-mesh and sliding-deforming-rotor-case-key and ADR 0932's mesh-recipe-region-selectors and validate-case-tool; Q4 (a), the twisted plate of F-420 now, the Phase VI blade later; Q5 (a), the user states the amplitude; Q6 (a), ADR 0446 Q1 to Q3 closed by reference (noted on F-421); Q7, the validation item on line 5.

Items entered: aerodamp-deforming-wall-modes = F-1050, mode-shape-wall-transfer = F-1051, aerodamp-operating-point-driver = F-1052, aeroelastic-stability-table = F-1053, mode-stress-strain-at-amplitude = F-1054, pitching-section-theodorsen-verification = F-1055, s809-pitch-damping-validation = F-1056, rotor-blade-frequency-domain-flutter = F-1057, flutter-study-case-file-and-mcp = F-1058, time-domain-two-way-blade-flutter = F-1059.

## Sources read (2026-11-30)

Written by the lead at the merge, in the form docs/process/lead-process.md asks for: the sources this scoping read are the
table "Sources read in this work" above (NASA CR-3940, NACA Report 496, NREL/TP-442-7817, the IRPWind open data set report,
STCF Appendix A2 and the ISUAAAT configuration page, each with where it was read). Two items stay named and not read, and
the registrations that use them must read or derive them: the oscillating-cylinder closed form (item 1) and Carta 1967.
