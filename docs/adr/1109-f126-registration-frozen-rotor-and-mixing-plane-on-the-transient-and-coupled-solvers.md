# ADR 1109: F-126 registration: the frozen-rotor and mixing-plane interfaces on the transient and coupled solvers

Status: **REGISTERED 2026-12-16, written before any code of F-126 and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f126-interfaces-transient-coupled.md` ([the brief](briefs/f126-interfaces-transient-coupled.md)) and
follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f126-interfaces-transient-coupled`, base 862fa34c492c8c331d1fed5177f596577d149643 (the brief's commit, on c7260ba40 of
main), worktree `E:/projects/cfd/rcfd/.claude/worktrees/f126-interfaces-transient-coupled`, scratch folder
`E:/projects/cfd/w49i-work/f126-interfaces-transient-coupled-scratch`.

Size (agent): partial; 1; 0; 1; 260000

(Expected partial: three solver paths each have to hold limits taken from the steady path, and one miss makes the part
partial; one further registration expected, for a miss or for the registry question; no heavy run on the shared machine,
the registered run is the full gate on GitHub; one question for the maintainer; about 260 000 bytes read.)

## Part

The gap's clause "transient and coupled solvers" of F-126: the frozen-rotor (MRF zone) and the mixing-plane (stage)
interfaces reached from the transient path (`solver.algorithm = "piso"` or `"pimple"`, iterative time advance) and from
the coupled path (`"coupled"`), opt-in. F-126's acceptance (a public compressor case) is not this part's; F-126 stays
partial whatever this part gives.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full. F-126's entry in `docs/roadmap.json` (acceptance, gap, note,
read by a script). ADR 0008 (MRF, the absolute-velocity formulation, its derivation and scope, lines 1 to 60 and the
component-diagonal finding). `crates/rcfd-fv/src/rotor_interface.rs` whole; `crates/rcfd-fv/src/sources.rs` (`MrfZone`);
the convecting-flux part of `crates/rcfd-fv/src/pimple.rs` (`PimpleSolver` fields, the outer loop's `phi_conv`);
`crates/rcfd-fv/src/coupled.rs` (header, constructor, momentum blocks); `crates/rcfd-api/src/mixing_run.rs` whole;
`crates/rcfd-api/src/sources.rs` (check, `from_case`, `evaluate`); the engine construction and the steady, coupled and
transient branches of `crates/rcfd-api/src/sim.rs`; `crates/rcfd-api/tests/rotor_interface.rs` (ADR 0055 R4, R5),
`crates/rcfd-api/tests/mixing_plane_run.rs` (ADR 0059 MP1 to MP9) and `crates/rcfd-api/tests/coupled.rs` (F-032);
`crates/rcfd-api/rules/feature_registry.json` (rules `mr_alg`, `mr_steady`, `mr_fractional`, feature `mixing_plane`);
`docs/process/tolerances.md`; the other F-126 briefs' lists of owned files. No source outside the repository is used.

## Which paths refuse the interfaces today, and with what message (base 862fa34c4)

| Id | Where | Case | Path | Message |
| --- | --- | --- | --- | --- |
| S1 | `crates/rcfd-api/src/sources.rs`, `check`, line 76-79 | an `mrf` source with `piso` or `pimple` | `sources.<n>.type` | `"mrf" sources are available with the steady algorithms (simple, simplec) only, not with "<alg>"` |
| S2 | same, line 65-69 | any source with `coupled` (or another algorithm without a hook) | `sources.<n>.type` | `momentum sources are available with the algorithms simple, simplec, piso and pimple, not with "<alg>" (it has no momentum-source hook)` |
| S3 | same, line 86-91 | any source with `piso`/`pimple` and `time_advance = "fractional_step"` | `sources.<n>.type` | `momentum sources are not available with solver.time_advance = "fractional_step" (no outer iteration to re-evaluate them in; use iterative)` |
| M1 | `crates/rcfd-api/src/mixing_run.rs`, `check`, line 83-89 | `mixing_plane.enabled` with any algorithm but `simple`/`simplec` | `mixing_plane.enabled` | `the mixing plane is available with the steady simple and simplec algorithms, not "<alg>"` |
| M2 | `crates/rcfd-api/src/sim.rs`, `Simulation::new`, line 2776-2782 | a mixing plane whose engine is not the steady segregated one (reached when M1 passed, e.g. a compressible engine) | `mixing_plane.enabled` | `the mixing plane is available with the steady simple and simplec algorithms` |

All five stay, word for word, for every case that does not ask for the new path. S3 stays also for a case that asks.

## Design

### The option

Two new boolean keys, default `false`, read nowhere else:

* `sources.<n>.transient_coupled`: an `mrf` source with this key `true` is accepted with `piso`, `pimple` (iterative time
  advance) and `coupled`. On another source type the key changes nothing (S2 stays for it on `coupled`, and the other
  types' own rules stay). On `simple`/`simplec` it changes nothing.
* `mixing_plane.transient_coupled`: the mixing plane is accepted with `piso`, `pimple` and `coupled`. With
  `time_advance = "fractional_step"` it is refused with a new message at `mixing_plane.transient_coupled`. On
  `simple`/`simplec` it changes nothing.

A case without either key `true` reaches no new line: the solvers get `None` for the new fields and the run loop takes no
new branch.

### The frozen rotor on the transient path, from first principles

ADR 0008 writes the steady zone equation `div(phi_rel u) + Omega x u = -grad p + div(nu grad u)`, `phi_rel = phi - (u_f .
S)`, `u_f = Omega x (x - x_0)`, from the identity `div(u (x) u) = div((u - u_f) (x) u) + (u_f . grad) u` with `div u_f = 0`.
For the unsteady equation: let the zone's cells stand for points fixed in the rotor, `x(t) = R(t) x'`, and let the
solved `u` be the absolute velocity in the rotor's basis, which coincides with the laboratory basis at the frozen
instant. The time derivative at a fixed rotor point of the components in the rotating basis is
`d'u/dt = du/dt|_x + (u_f . grad) u - Omega x u` (chain rule for the moving point, plus the rotation of the basis
vectors, `de_i/dt = Omega x e_i`). The laboratory momentum equation `du/dt|_x + div(u (x) u) = -grad p + div(nu grad u)`
then becomes, with the identity above,

    d'u/dt + div(phi_rel u) + Omega x u = -grad p + div(nu grad u),

exactly, with no assumption of axisymmetry; the pressure gradient and the Laplacian do not change under a rotation of the
basis. On the frozen mesh the discrete time derivative of the zone's cells is `d'u/dt`, so the transient frozen rotor is
the PISO/PIMPLE step with (a) the convecting flux of the momentum predictor replaced by `phi_rel` in the zone, exactly as
the steady kernel does (the offset `u_f . S` on faces whose two cells are in the zone, zero on the interface and the
boundary, which must be surfaces of revolution, the same check), and (b) the acceleration `-Omega x u` added as the
explicit source of each outer iteration through the existing hook (ADR 0045), as `rotating_frame` is on `pimple`. Its
steady state is the steady MRF solution of ADR 0008. The frame-change identity at the interface is the identity for the
absolute velocity (ADR 0008, "Frozen-rotor interface"), so nothing is added at the interface faces. Continuity, the
pressure equation and the flux correction keep the absolute `phi`.

Code: a field `PimpleSolver::conv_flux_offset: Option<Vec<f64>>` (default `None`), subtracted from `phi_conv` after the
existing selections of the convecting flux (BDF2 extrapolation, moving mesh, frozen convecting flux), in the PISO/PIMPLE
step only (the fractional step is refused, S3). `Simulation::new` sets it from `Sources::frame_flux` on the transient
engine. The hook already passes `Sources::evaluate`, which holds `-Omega x u` of every MRF zone.

### The frozen rotor on the coupled path

The coupled solver (F-032) assembles `M_k` with `convection(&g, &self.phi, ...)` and has a balanced-force `body_force`.
The same two parts: a field `CoupledSolver::conv_flux_offset: Option<Vec<f64>>` (default `None`), subtracted from the
flux handed to `convection` in the momentum blocks only, and, in the coupled branch of the run loop, the sources' force
of the current iterate added to the coupled body force before each iteration (only when sources exist). The steady
kernel's `component_diag_correction` (ADR 0008, a fix of the SIMPLE H operator at symmetry planes) has no counterpart in
the coupled matrix and is not added; the cases below have no symmetry plane.

### The mixing plane on the transient and coupled paths

`MixingRun::exchange` needs the velocity, the pressure and the flux of the run, which the PIMPLE and the coupled solver
both hold. Transient: before each time step whose number of completed steps is a multiple of `every`, the exchange runs
on the solver's fields, so the installed per-face conditions act through the step (relaxed by `relax` per exchange as on
the steady path). The run ends at `end_time`; `res_mixing` is monitored per step. Coupled: before each iteration, as on
the steady path, and the converged flag requires `MixingRun::converged()` as on the steady path. The plane stays a
steady model (the circumferential average of the current state); on a transient run it is the plane's state at each
step, not a rotor-stator interaction model.

## Checks (rule 14)

All tests are in the new file `crates/rcfd-api/tests/f126_interfaces_transient_coupled.rs`. Common set-ups:
**R4** is ADR 0055's R4 (`annulus_3d_interface`, 48 x 8 x 3 under 48 x 11 x 4, `r_in` 0.5, `r_out` 1, `lz` 0.8, `nu`
0.1, walls and inlet moving at (0, 0, 1), outlet open, MRF zone the lower block with `Omega` 5) with the initial velocity
(0, 0, 1). **R5** is ADR 0055's R5 (Taylor-Couette, 48 x 16 x 2 under 48 x 11 x 3, `lz` 0.4, inner wall at `Omega_i` 1,
`V_i` 0.5, ends open, MRF zone the lower block, `z < 0.2`). **MPT** is ADR 0059's MP7 set-up (`annulus_3d_stage`, 48 x 8
x 4 under 48 x 8 x 6, free-vortex inlet with the circumferential distortion `1 + 0.3 x/r`, swirling walls, 8 bands,
`relax` 0.5, `every` 1), with these changes fixed now: no MRF source, `zmax` open (`velocity = "zero_gradient"`,
`pressure = "fixed"`, 0) in place of the radial-equilibrium outlet, which the coupled path does not take. Transient runs:
`dt` and `end_time` as each row says, `n_outer` 3 for `pimple`, `n_correctors` 2, `time_scheme` euler. Coupled runs:
`non_orthogonal_correctors = 0` (the coupled path refuses 1), and the SIMPLEC run they are compared with is the same.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| R | this registration is the first commit of this work, alone, before any code or run | first and alone | rule 1 | as stated | exact | code verification |
| K1 | `t1_refusals_kept_without_the_key`: S1 (`piso`, `pimple`), S2 (`coupled`), M1 (`piso`, `pimple`, `coupled`) on R5-type cases, each with the key absent and with the key `false`; S2 also for a `porous` source with `transient_coupled = true` on `coupled` | each (path, message) of the table above present, equal to the base text | the brief ("keep every such message"); tolerance table row 1 | equal | exact | unchanged default output |
| K2 | `t2_key_is_a_no_op_on_the_steady_path`: the small R5 case of ADR 0059's MP5 (24 x 6 x 2 under 24 x 8 x 3) on SIMPLEC with `sources.rotor.transient_coupled` absent and `true`, 60 iterations; the MPT case on SIMPLEC with `mixing_plane.transient_coupled` absent and `true`, 60 iterations | bits of `ux`, `uy`, `uz`, `p` and the flux equal | rule 3; tolerance table row 1 | equal | exact | unchanged default output |
| K3 | `t9_fractional_step_refusals_with_the_key`: S3 kept with the key `true`; the mixing plane with the key and `fractional_step` refused at `mixing_plane.transient_coupled` | S3 text equal; an error at that path | the brief (S3 kept); design | as stated | exact | unchanged default output |
| T3 | `t3_piso_frozen_rotor_holds_uniform_axial_flow`: R4 on `piso` with the key, `dt` 0.02, `end_time` 0.4 (20 steps), from the exact state | max abs(u - (0,0,1)) <= 1e-6; pressure range <= 1e-6; in/out and interface flux error <= 1e-9 of the inflow; relative-frame against absolute interface flux <= 1e-12 | tolerance table row 3 (closed form exact for the discrete problem, 1e-6 to 1e-9); the same four limits as ADR 0055 R4 | 1e-12; 1e-12; 1e-14; 1e-15 | 1e6; 1e6; 1e5; 1e3 | code verification |
| T4 | `t4_pimple_frozen_rotor_taylor_couette`: R5 on `pimple` with the key, `dt` 0.05, `end_time` 5 (100 steps; slowest viscous mode `nu (pi/(r_o - r_i))^2` = 3.9 1/s, so e^-19 left), lower zone `Omega` 1 and 0 | (a) each within 2e-2 V_i of the analytic `u_theta`; (b) the two within 1e-2 V_i of each other; (c) `Omega` 1 within 1e-3 V_i of the SIMPLEC run of the same case (4000 iterations, tolerance 1e-10) | (a), (b): ADR 0055 R5, the limits F-126 registered for the same case on the steady path; (c): F-032's limit for two solvers of the same discrete problem up to the pressure-velocity coupling (`crates/rcfd-api/tests/coupled.rs`, 1e-3 of the driving speed) | (a) 1.3e-2; (b) 5e-3; (c) 2e-4 | 1.5; 2; 5 | solution verification |
| T5 | `t5_coupled_frozen_rotor_holds_uniform_axial_flow`: R4 on `coupled` with the key, `non_orthogonal_correctors` 0, 300 iterations, tolerance 1e-10, from the exact state | as T3 | as T3 | as T3 | as T3 | code verification |
| T6 | `t6_coupled_frozen_rotor_taylor_couette`: R5 on `coupled` with the key, 2000 iterations, tolerance 1e-10, `Omega` 1 and 0 | (a), (b) as T4; (c) `Omega` 1 within 1e-3 V_i of the SIMPLEC run of the same case with `non_orthogonal_correctors` 0 | as T4 | (a) 1.5e-2; (b) 5e-3; (c) 3e-4 | 1.3; 2; 3 | solution verification |
| T7 | `t7_pimple_mixing_plane`: MPT on `pimple` with `mixing_plane.transient_coupled`, `dt` 0.05, `end_time` 20 (400 steps, 25 through-flow times of `lz/W`) | `res_mixing` <= 1e-8 (MP1); per-band mass mismatch <= 1e-7 and total <= 1e-9 (MP2); duct in/out mass <= 1e-9 (MP2); per-band angular-momentum mismatch <= 1e-7 (MP3); polar spread of the installed `plane_in` velocity per band <= 1e-12 (MP7) | ADR 0059 MP1, MP2, MP3, MP7, the limits F-126 registered for the same exchange on the steady path | 1e-10; 1e-9, 1e-11; 1e-11; 1e-9; 1e-15 | 100; 100, 100; 100; 100; 1e3 | code verification |
| T8 | `t8_coupled_mixing_plane`: MPT on `coupled` with `mixing_plane.transient_coupled`, `non_orthogonal_correctors` 0, 3000 iterations, `mixing_plane.tolerance` 1e-9 | as T7 | as T7 | as T7 | as T7 | code verification |
| B | `baseline_hashes` and every other test of the workspace in the registered gate run | ok, or failed in the base run too | rule 3; the brief | ok | exact | unchanged default output |
| G | the registered gate run (below) | met by the gate rule | the brief | met | exact | unchanged default output |
| F | `cargo fmt -p rcfd-fv -p rcfd-api --check`; `cargo clippy -p rcfd-fv -p rcfd-api --all-targets -- -D warnings`; `python scripts/roadmap_proposals.py check --start 1184`; `python scripts/process_report.py --check` | clean; clean; ok; ok but a generated file that is only not current | rule 7; the brief | clean | exact | code verification |

### Negative controls and mutations (rule 16)

Run on a scratch copy of the final code, each against the one test that should catch it, once:

| Id | Mutation | Should be caught by |
| --- | --- | --- |
| X1 | the PIMPLE step ignores `conv_flux_offset` (momentum convected with the absolute flux) | T4 (c) |
| X2 | the coupled momentum blocks ignore `conv_flux_offset` | T6 (c) |
| X3 | the coupled branch does not add the sources' force (`-Omega x u` dropped) | T6 (c) |
| X4 | the transient branch skips the mixing exchange | T7 |
| X5 | `sources::check` ignores the key (S1 bypassed for every `mrf` source on `pimple`) | K1 |

X1 is committed as `crates/rcfd-api/tests/f126_interfaces_transient_coupled.mutation.patch`, first line
`# expect-fail: cargo test -p rcfd-api --release --test f126_interfaces_transient_coupled t4_pimple_frozen_rotor_taylor_couette`.

Negative control within the tests: T4 (b) and T6 (b) compare two frame speeds, so a frame that does nothing passes (b)
only if (a) and (c) also hold; K2 is the control that the key is inert where it is not needed.

## Local runs and the registered run

Locally (CARGO_BUILD_JOBS=2, own `CARGO_TARGET_DIR` in the scratch folder, free commit memory at least 12 GB checked
before each build): `cargo check`, fmt and clippy of `rcfd-fv` and `rcfd-api`, the new test file in release, and each
mutation against its one test. These local runs of the new test file are not the registered run.

The registered run is one full gate on GitHub, made once, on the final head:
`git push origin HEAD:refs/heads/gate/f126-interfaces-transient-coupled`, then
`gh workflow run gate.yml --ref gate/f126-interfaces-transient-coupled -f os=windows-latest -f shards=4`, waited for in the
background. **Gate rule:** the run is met when every test this work added (the nine tests of the new file) is in its test
log as `ok`, and its set of failed tests holds no test that is not failed in the base run 49646095945 at c7260ba40; a
failed test outside the base's set is this work's miss until shown otherwise, with the evidence. After the run is read the
branch is deleted from origin. If the push or the dispatch is denied, the work stops and reports the commands.

## Decision rule

**Done** for this part if every row above holds in the registered run with no amendment, the defaults are bit-identical
(K1, K2, B) and each mutation X1 to X5 is caught; **partial** otherwise. F-126 itself stays partial: its acceptance (a
public compressor case) and the other clauses of its gap are other parts' work.

## Files

Changed: `crates/rcfd-fv/src/pimple.rs` (the new field, its default and the subtraction), `crates/rcfd-fv/src/coupled.rs`
(the new field, its default and the subtraction), `crates/rcfd-api/src/sources.rs` (the key in `check` and the schema of a
source, if the schema is there; else `crates/rcfd-api/src/schema.rs`), `crates/rcfd-api/src/mixing_run.rs` (the key in
`schema` and `check`), `crates/rcfd-api/src/sim.rs` (the engine set-up and the coupled and transient branches). New: the
test file and its mutation patch, `docs/roadmap/proposals/1109-F-126.json`, this ADR. No golden, hash table, existing test,
`docs/roadmap.json` or ledger is changed. The feature registry is not changed (open question Q1).

## Open question (rule 6)

* **Q1.** `crates/rcfd-api/rules/feature_registry.json` states `mr_steady` (an `mrf` source requires an algorithm other
  than `piso`/`pimple`), `mr_alg` and the `mixing_plane` feature's checks as the code's refusals. With the key those rules
  describe the default only; the registry "refuses nothing" (`features.rs`), so no run changes, but its evaluation would
  report an opt-in case. Options: (a) leave the registry to its owner and propose a follow-up that adds the key to the
  conditions; (b) edit the registry here. Recommendation (a): the registry is not in this brief's files.

## Not covered

Sliding meshes, moving meshes and the fractional step with either interface; turbulence models, energy and the other
sources on the coupled path; the steady kernel's component-diagonal correction on the coupled and transient paths;
symmetry planes in an MRF zone on those paths; any time-accurate rotor-stator interaction (that is the sliding interface
of F-303); F-126's acceptance.

## Addendum 1: results (2026-12-16)

Code head 985d8eb89dc7540beb062e8450389820b438686b (commits 559e10a95, the code and tests; 985d8eb89, the committed
mutation). The registered run is gate run 49808198901 on that head (`gate.yml`, windows-latest, 4 shards), made once.
fmt and clippy passed in all four shards; the test step failed in all four.

### Checks

| Id | Limit | Measured (gate run 49808198901 unless said) | Met |
| --- | --- | --- | --- |
| R | first commit, alone | 416658e67, the ADR alone | met |
| K1 | 13 (path, message) pairs equal to the base | 13 equal; `t1_refusals_kept_without_the_key` ok | met |
| K2 | bits equal | equal; `t2_key_is_a_no_op_on_the_steady_path` ok | met |
| K3 | S3 equal; mixing refused at the key | as stated; `t9_fractional_step_refusals_with_the_key` ok | met |
| T3 | 1e-6; 1e-6; 1e-9; 1e-12 | 8.9e-16; 0; 4.2e-15; 1.9e-16 (local run); `t3_...` ok | met |
| T4 | (a) 2e-2; (b) 1e-2; (c) 1e-3 V_i | (a) 7.68e-3, 7.68e-3; (b) 1.54e-3; (c) 6.76e-3 (local run); `t4_...` FAILED in the gate | **missed** (c) |
| T5 | as T3 | 0; 0; 4.2e-15; 1.9e-16 (local run); `t5_...` ok | met |
| T6 | as T4, (c) against SIMPLEC without non-orthogonal correction | (a) 8.27e-3, 8.27e-3; (b) 1.49e-3; (c) 6.88e-3 (local run); `t6_...` FAILED in the gate | **missed** (c) |
| T7 | 1e-8; 1e-7, 1e-9; 1e-9; 1e-7; 1e-12 | 6.7e-16; 1.1e-15, 1.9e-16; 2.1e-15; 9.1e-16; 7.8e-16 (local run); `t7_...` ok | met |
| T8 | as T7 | 3.0e-10; 7.6e-11, 3.3e-14; 6.0e-15; 7.8e-11; 8.9e-16 (local run); `t8_...` ok | met |
| B | ok, or failed in the base | `baseline_hashes` (3 tests) ok; 8 settings-hash tests failed outside the base (below) | **missed** |
| G | gate rule | 2 of this work's 9 tests failed, 9 further failures outside the base set | **missed** |
| F | clean | local: rustfmt --check of the 7 touched files exit 0, clippy of rcfd-fv and rcfd-api exit 0; gate fmt and clippy success; proposals and process report below | met |

The gate log prints no numbers for passing tests' asserts beyond the local runs' (same code, same head); the measured
numbers above are those of the local release run of the head's test file, and the gate gives the ok/FAILED of each.

### The gate run against the base

Base run 49646095945 at c7260ba40 failed: `sa_beam_opt_ins_default_f672_bits::b_m_the_record_of_main`,
`feature_registry_f1112::z3c_solid_files_accepted_and_no_violation`,
`feature_registry_f1113::z3c_solid_files_accepted_and_no_violation`,
`rcfd_workspace::view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn`. All four fail in run 49808198901 too. Failed
there and not in the base:

* `f126_interfaces_transient_coupled::t4_pimple_frozen_rotor_taylor_couette`, `...::t6_coupled_frozen_rotor_taylor_couette`:
  the registered misses of T4 (c) and T6 (c).
* `case_hashes_w48u::h1_case_files_are_unchanged_against_the_base_record`, `design_journal_f274::b_the_bytes_of_main`,
  `dispersion_f255::d2_dispersion_case_settings_hash_matches_the_base_record`, `dispersion_f255::d2_written_default_keeps_the_hash`,
  `erosion_presets_f254::g8_settings_hashes_without_a_preset_are_unchanged`,
  `film_gas_f292::d3_film_case_settings_hash_matches_the_base_record`, `film_gas_f292::d3b_settings_hash_with_the_gas_keys`,
  `inverse_volume_f290::d0_hashes_of_cases_without_the_value_are_unchanged`,
  `wall_pressure_defaults_flip::d0_texts_and_defaults`: **this work's miss**. Each compares a case's settings hash with a
  record (e.g. D0 piston `88064a268a27706d`, recorded `536d14dc8993d75b`; H1 29 of 41 differ). The two new keys
  (`sources.<n>.transient_coupled`, `mixing_plane.transient_coupled`) enter the settings hash with their default, so
  every case's settings hash moved although no solver output did (`baseline_hashes` ok, K2 bit-equal). The schema has the
  remedy, `.hash_omit_default()`, which the new keys did not use.
* `write_new_f998::n3_negative_control_a_shared_plain_write_is_read_partially` (crate `rcfd-project`): not this work's.
  `rcfd-project` depends on `rcfd-core` only, which this work does not change; the test is a race negative control
  (N3: `partial: 0` of 1 860 reads) whose outcome depends on timing.

### Diagnosis of T4 (c) and T6 (c)

Not run as registered checks, so recorded as diagnosis only (temporary ignored tests, not committed, local release runs):
on the same R5 case **with no source at all**, PIMPLE differs from SIMPLEC by 6.80e-3 V_i and the coupled solver from
SIMPLEC (both without non-orthogonal correction) by 6.92e-3 V_i, the same as with the MRF zone (6.76e-3, 6.88e-3). The
PIMPLE run at t = 5 equals the one at t = 10 to 4.7e-9 V_i and one with `dt` 0.01 is 6.97e-3 V_i from SIMPLEC, so it is
a converged steady state. The MRF zone moves each path's own solution by 1.54e-3 (PIMPLE), 1.49e-3 (coupled) and 0.91e-3
(SIMPLEC) V_i. Cause: the limit of (c), taken from F-032's cavity, assumes the two solvers give the same discrete steady
state to 1e-3; on this non-conformal annulus their face-flux (Rhie-Chow) treatments differ by 6.8e-3 V_i with or without
the frame. The defect is in the set-up of (c), not in the interface path; (a) and (b) hold on both paths.

### Mutations (local, scratch copy of 985d8eb89, release)

| Id | Test | Result |
| --- | --- | --- |
| X1 (PIMPLE offset dropped) | T4 | caught by (b): 2.00e-2 V_i (1e-2); (c) 2.06e-2 |
| X2 (coupled offset dropped) | T6 | caught by (b): 2.00e-2 V_i |
| X3 (coupled MRF force dropped) | T6 | caught by (b): 2.02e-2 V_i |
| X4 (transient exchange skipped) | T7 | caught: res_mixing 1.0, mass band 2.8e-2 |
| X5 (S1 bypassed) | K1 | caught |

X1 to X3 are caught by (b), which holds on the unmutated code, so the catches do not rest on the (c) miss.

### Deviations

* A sixth refusal, not in the registration's table: `sim.rs` `Simulation::new` refuses sources on the coupled engine at
  path `sources` with `momentum sources is not supported by solver.algorithm = "coupled" (closed-domain laminar flow
  only)`. The first local run met it (T5, T6 could not build); the code now lets a case through only when every source is
  an `mrf` zone with the key, so the message stays for every other case. It is not covered by K1.
* Local release runs of the test file were made before the gate (allowed by the brief); none changed a limit or a test.

### Size

Actual: partial; 1; 0; 2; about 300 000 bytes read.

### Decision

**Partial** by the registered rule: T4 (c), T6 (c) and B missed in the registered run, and the gate rule is not met. What
holds: the frozen rotor runs on piso, pimple and coupled and the mixing plane on pimple and coupled, opt-in, with the
analytic, frame-invariance, exact-state and exchange-conservation limits met and every refusal kept.

## Open questions for the maintainer

* **Q1** (registration): the feature registry's `mr_steady`, `mr_alg` and `mixing_plane` entries describe only the
  default now. (a) leave them, follow-up adds the key to the conditions; (b) edit them on this branch. Recommendation (a).
* **Q2**: the settings-hash miss. (a) a follow-up under F-126 (rule 13) that adds `.hash_omit_default()` to both keys and
  registers the eight hash tests as its check; (b) take the moved hashes as an edit of the hash records (not an additive
  edit, needs the maintainer's word). Recommendation (a): it restores every recorded hash without touching a record.
* **Q3**: T4 (c), T6 (c). (a) the same follow-up registers a corrected (c): each path against itself without the frame
  (the frame's effect), or against SIMPLEC with a limit derived from the no-frame difference; the old tests become
  `*_known_miss` records; (b) accept (a) and (b) of T4/T6 as the verification. Recommendation (a).

## For the lead: roadmap entries

> Status: partial (F-126 stays partial).

> Note: ADR 1109, 2026-12-16, partial: the frozen rotor (MRF zone) runs on piso, pimple and coupled and the mixing plane on pimple and coupled, opt-in by sources.<n>.transient_coupled and mixing_plane.transient_coupled, every refusal kept for other cases; Taylor-Couette within 7.7e-3 / 8.3e-3 V_i of the analytic (2e-2), exact axial state to 1e-15, plane conservation to 1e-10, five mutations caught; missed: the comparison with SIMPLEC (6.8e-3 V_i, limit 1e-3, the same without the frame) and eight settings-hash records moved by the new keys (gate run 49808198901).

> Gap: The acceptance (a public compressor case reproducing pressure ratio and efficiency within published scatter) is not attempted. Also missing: MRF on the bladed FAN-01 passage, compressible mixed-out state, rothalpy, a downstream-velocity constraint; the transient/coupled interface keys of ADR 1109 move every case's settings hash (needs hash_omit_default) and its SIMPLEC comparison missed.

## Answers of the maintainer (2026-12-16)

Written by the agent from the lead's message of 2026-12-16: Q1 and Q2 taken at the recommendation (the maintainer's
standing instruction of 2026-11-26); Q3 in part (a corrected check is registered; t4 and t6 stay as they are, failing on
(c), neither edited nor ignored, until the maintainer's word on whether a test that records a known miss may be kept as an
ignored record; until then the branch is not merged).

## Amendment 1: registration of the follow-up of the misses (2026-12-16)

Status: **REGISTERED 2026-12-16, written before any code of this follow-up and before any run of its checks**, committed
alone. A follow-up of F-126's misses under rule 13, registered in this ADR as the lead asked. It follows
`docs/process/agent-rules.md`, version 6, and the brief `docs/adr/briefs/f126-interfaces-transient-coupled.md`. Base:
dbbc78c6ff24fbcebed8ce1ad2503fdaef34e8c2.

Size (agent): partial; 0; 0; 1; 20000

(Expected partial: t4 and t6 keep failing on (c) by the lead's word, so the gate cannot meet "done"; no further
registration; no heavy local run; one question (Q3's record) stays with the maintainer; about 20 000 bytes to read.)

### What was read

`crates/rcfd-core/src/settings.rs` lines 170-180 and 755-800: `Schema::hash_omit_default` leaves a field out of
`SettingsTree::content_hash` while it holds its default (`hash_view`, also inside the items of a named collection such as
`sources.*`); ADR 0156 D6 is the record of that mechanism. `crates/rcfd-api/tests/inverse_volume_f290.rs` D0 (lines
175-190). The gate logs of run 49808198901.

### Design

* **Q2**: `.hash_omit_default()` on `sources.<n>.transient_coupled` and `mixing_plane.transient_coupled`. Every case that
  does not set a key to `true` then hashes as at the base; no record is edited.
* **Q3, (c2)**: on R5 (Omega 1 in the lower zone), each path with the frame against the same path with the
  `[sources.rotor]` section removed (no frame), both run as in T4 and T6. The physical solution is the same in both
  (ADR 0055 R5: the frame of a zone whose boundary is a surface of revolution does not change the absolute flow), so the
  difference is the frame's discretisation effect on that path. Limit: 1e-2 V_i, the frame-invariance limit ADR 0055 R5 (b)
  registered for the same case on the steady path. Disclosure: addendum 1's diagnosis already measured these two
  differences (1.54e-3 and 1.49e-3 V_i); the limit is not taken from them but from R5 (b), unchanged.
* **Q1**: the registry entries stay; the follow-up is written into the proposal file.
* **Proposal for t4 and t6** (the maintainer's question): rename neither and edit neither; after the maintainer's word,
  (a) keep each as an ignored `*_known_miss` record with its limits intact and (c2) as the passing check (recommended), or
  (b) keep them failing as they are and not merge the branch.

### Checks

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| A1 | this amendment is committed alone, before the code it covers | alone, first | rule 1; rule 13 | as stated | exact | code verification |
| H1 | the eight settings-hash tests that failed in run 49808198901 (`case_hashes_w48u::h1_case_files_are_unchanged_against_the_base_record`, `design_journal_f274::b_the_bytes_of_main`, `dispersion_f255::d2_dispersion_case_settings_hash_matches_the_base_record`, `dispersion_f255::d2_written_default_keeps_the_hash`, `erosion_presets_f254::g8_settings_hashes_without_a_preset_are_unchanged`, `film_gas_f292::d3_film_case_settings_hash_matches_the_base_record`, `film_gas_f292::d3b_settings_hash_with_the_gas_keys`, `inverse_volume_f290::d0_hashes_of_cases_without_the_value_are_unchanged`) and `wall_pressure_defaults_flip::d0_texts_and_defaults`, in the registered gate run, no file of theirs or record edited | ok | rule 3; tolerance table row 1 | ok | exact | unchanged default output |
| H2 | `baseline_hashes` in the registered gate run | ok | rule 3 | ok | exact | unchanged default output |
| C2a | `t10_pimple_frame_against_no_frame`: R5 on pimple (`PIMPLE_R5`, `end_time` 5), Omega 1 with the key against the same case without the source | max over cells of the polar velocity difference <= 1e-2 V_i | ADR 0055 R5 (b) | 2e-3 | 5 | solution verification |
| C2b | `t11_coupled_frame_against_no_frame`: as C2a on coupled (2000 iterations, tolerance 1e-10) | <= 1e-2 V_i | ADR 0055 R5 (b) | 2e-3 | 5 | solution verification |
| G2 | the registered gate run | its failed set is the base's four (run 49646095945) plus `t4_pimple_frozen_rotor_taylor_couette` and `t6_coupled_frozen_rotor_taylor_couette`, failing on (c) only; every other test of the file ok | the lead's word; the brief's rule | as stated | exact | unchanged default output |
| F2 | rustfmt `--check` of the touched files, clippy of rcfd-api, `roadmap_proposals.py check`, `process_report.py --check` | clean; ok; ok but a generated file only not current | rule 7 | clean | exact | code verification |

Expected failed set, stated now: the base's four, t4 and t6 (each on (c), their (a) and (b) holding). The race negative
control `write_new_f998::n3_negative_control_a_shared_plain_write_is_read_partially` failed in run 49808198901 outside the
base; if it fails again it is recorded against G2 as a failure not of this work, with addendum 1's evidence, and G2 counts
as missed.

### Mutations

| Id | Mutation | Should be caught by |
| --- | --- | --- |
| X6 | `.hash_omit_default()` removed from `mixing_plane.transient_coupled` | `inverse_volume_f290::d0_hashes_of_cases_without_the_value_are_unchanged` |
| X7 | X1 (the PIMPLE offset dropped) | C2a |

Run once each on a scratch copy of the final code, locally, against the one test named.

### Decision rule

Done for the registered part only if every row of the registration and of this amendment holds in the registered run with
no further amendment; since t4 and t6 fail on (c) by design here, the outcome is **partial**, and the record says which
rows hold. The registered run is one full gate on the final head, as the brief describes.

## Answers of the maintainer (2026-12-16), second

Relayed by the lead the same day. The maintainer's words: "ignore is as known miss". A test whose registered check was
wrongly set up may be kept as an ignored known-miss record beside its corrected replacement.

## Amendment 2: t4 and t6 split by the maintainer's answer (2026-12-16)

Status: **REGISTERED 2026-12-16, written before the code it covers and before the registered run of amendment 1**,
committed alone. It changes amendment 1 where they differ; everything else in amendment 1 stands (H1, H2, C2a, C2b, X6, X7,
F2).

* `t4_pimple_frozen_rotor_taylor_couette` and `t6_coupled_frozen_rotor_taylor_couette` keep (a) and (b) as live tests, with
  the limits of the registration (2e-2 and 1e-2 V_i) unchanged.
* The (c) comparison as registered (against SIMPLEC, 1e-3 V_i) becomes the ignored records
  `t4_pimple_against_simplec_known_miss` and `t6_coupled_against_simplec_known_miss`, unchanged otherwise. The limit and the
  measured value are in the ignore reason: 6.76e-3 V_i (t4) and 6.88e-3 V_i (t6), from addendum 1. The cause, a set-up
  defect, is in addendum 1's diagnosis.
* The corrected (c2), C2a and C2b of amendment 1, is the live check of the frame.
* X1 committed: its `# expect-fail:` line names `t4_pimple_frozen_rotor_taylor_couette`, which still exists and runs; X1
  was caught by (b) there (2.00e-2 against 1e-2), which stays live.

**G2, replaced.** The registered gate run on the final head is met when its failed set holds no test that is not failed in
base run 49646095945. Expected failed set, stated now: the base's four only. If the race control
`write_new_f998::n3_negative_control_a_shared_plain_write_is_read_partially` fails, it is recorded with addendum 1's
evidence (its crate depends on `rcfd-core` only) and G2 counts as missed.

**Decision rule, replaced.** **Done** for this registered part if every row of the registration that is not a `known_miss`
record holds, together with every row of amendments 1 and 2, in the registered run, the defaults are bit-identical (K1, K2,
H1, H2) and X1 to X7 are caught. Otherwise **partial**. F-126 itself stays partial.

Size (agent), for amendment 1 and this one together: done; 0; 0; 0; 25000

## Addendum 2: results of amendments 1 and 2 (2026-12-16)

The registered run of amendments 1 and 2 is gate run 49837578041 (`gate.yml`, windows-latest, 4 shards) on head
405cb430b10cfe372ec3df06f7b701dc39f30205, made once; conclusion failure. The gate branch was deleted after the run was read.

### Checks

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| A1 | amendments alone, before their code | 2a7245c84 and 70bcd5fc9 alone, before 405cb430b | met |
| H1 | the nine tests ok, nothing edited | seven ok (`dispersion_f255` d2 x2, `erosion_presets_f254` g8, `film_gas_f292` d3/d3b, `inverse_volume_f290` d0, `wall_pressure_defaults_flip` d0); `case_hashes_w48u::h1` and `design_journal_f274::b_the_bytes_of_main` FAILED | **missed** |
| H2 | `baseline_hashes` ok | `cavity_paths`, `heated_cavity_paths`, `shipped_cases` ok | met |
| T4 (a), (b) | 2e-2, 1e-2 V_i | ok in the gate; local 7.68e-3, 1.54e-3 | met |
| T6 (a), (b) | 2e-2, 1e-2 V_i | ok in the gate; local 8.27e-3, 1.49e-3 | met |
| C2a | 1e-2 V_i | ok in the gate; local 1.536e-3 | met |
| C2b | 1e-2 V_i | ok in the gate; local 1.487e-3 | met |
| t4/t6 `*_known_miss` | records, ignored | ignored in the gate; local 6.762e-3, 6.883e-3 (limit 1e-3) | known miss |
| G2 | failed set = the base's four | the base's four plus `case_hashes_w48u::h1_case_files_are_unchanged_against_the_base_record`, `design_journal_f274::b_the_bytes_of_main`, `runner_w47b::s1_concurrency_never_exceeds_max_runs`, `write_new_f998::n3_negative_control_a_shared_plain_write_is_read_partially` | **missed** |
| F2 | clean; ok | rustfmt `--check` clean, clippy of rcfd-api clean; the two scripts as shown in the report | met |

All other tests of the test file are ok in the gate: t1, t2, t3, t5, t7, t8, t9, t10, t11. The rows of the registration
(K1, K2, K3, T3, T5, T7, T8) hold as in addendum 1.

### The failures outside the base

* `case_hashes_w48u::h1` (H1: 41 recorded, 29 differ): every difference is in the `toml` and `json` text columns; the
  settings, mesh and cell columns equal the record. The test removes from the written text only the eight default keys
  of its `DEFAULT_KEYS` list (ADRs 0156, 0181, 0183, 0190, 0193); `Case::to_toml` and `Case::to_json_string` now also
  write `transient_coupled = false`, which `hash_omit_default` leaves out of the hash only. **This work's miss.** The
  remedy needs either an edit of an existing test (the list) or a written text that leaves the two keys out at their
  default (Q4).
* `design_journal_f274::b_the_bytes_of_main` (12 of 48 items differ: the replies of `design_create_study` and
  `design_create_variant` and `study.json`): the replies and records carry the written case text
  (`crates/rcfd-api/src/design/tools.rs`, `study.rs`). Taken as the same cause; not shown separately. **This work's miss.**
* `runner_w47b::s1_concurrency_never_exceeds_max_runs`: its positive part held (max_runs 2: 2 by status, 2 by OS); its
  negative control saw 1 OS process for 3 runs ("the sampler does not see an over-subscription of 2"). `rcfd-runner`
  depends on `rcfd-project`, which depends on `rcfd-core`; this work changes no file of those crates
  (`git diff --stat 862fa34c4..HEAD`: rcfd-api and rcfd-fv only). Not this work's: a timing-dependent control.
* `write_new_f998::n3`: as in addendum 1, not this work's.

### Mutations

| Id | Test | Result |
| --- | --- | --- |
| X6 (`hash_omit_default` removed from `mixing_plane.transient_coupled`) | `inverse_volume_f290::d0` | caught: piston `88064a268a27706d` against recorded `536d14dc8993d75b` |
| X7 (X1) | C2a | caught: 2.00e-2 V_i (1e-2) |

X1 to X5 as in addendum 1.

### Size

Actual (amendments 1 and 2): partial; 0; 0; 1; about 120 000 bytes read.

### Decision

**Partial** by amendment 2's rule: H1 and G2 missed (two of the nine hash tests compare the written case text, which the
new keys change). What holds: every live check of the frame and the plane (T3 to T8 (a)/(b), C2a, C2b), K1, K2, H2 and
X1 to X7 caught.

## Open questions for the maintainer (addendum 2)

* **Q4**: the written text lists the two new keys at their default. (a) a follow-up under F-126 (rule 13) that marks the two keys
  with a new schema flag that leaves them out of the written text while they hold their default, in `rcfd-core`'s settings
  writer (a shared file this brief does not own; a new flag, since the earlier keys of `DEFAULT_KEYS` are hash-omitted and
  written, and their text must not move), registered with `case_hashes_w48u::h1` and `design_journal_f274::b` as its
  checks; (b) the maintainer approves adding the two keys to `DEFAULT_KEYS` of `case_hashes_w48u.rs` and re-recording
  the changed rows of `design_journal_f274.tsv` (an edit of an existing test and a record, not additive).
  Recommendation (a): the default bytes come back without an edit of a test or a record.

## For the lead: roadmap entries (addendum 2, replaces those above)

> Status: partial (F-126 stays partial).

> Note: ADR 1109, 2026-12-16, partial: the frozen rotor (MRF zone) runs on piso, pimple and coupled and the mixing plane on pimple and coupled, opt-in by sources.<n>.transient_coupled and mixing_plane.transient_coupled, every refusal kept for other cases; Taylor-Couette within 7.7e-3 / 8.3e-3 V_i of the analytic (2e-2), the frame's effect 1.5e-3 V_i (1e-2), plane conservation to 1e-10, seven mutations caught; missed: the written case text lists the new keys at their default (two text records moved, gate run 49837578041); the SIMPLEC comparison is a known-miss record.

> Gap: The acceptance (a public compressor case reproducing pressure ratio and efficiency within published scatter) is not attempted. Also missing: MRF on the bladed FAN-01 passage, compressible mixed-out state, rothalpy, a downstream-velocity constraint; the transient/coupled keys of ADR 1109 are written in the case text at their default (case_hashes_w48u h1, design_journal_f274 b), and the feature registry's conditions do not name them.

> Follow-up: title "F-126 follow-up (rule 13): the transient/coupled interface keys of ADR 1109 left out of the written case text at their default"; deps F-126; acceptance: Every limit not stated here is registered in the ADR before the run. A new schema flag leaves sources.<n>.transient_coupled and mixing_plane.transient_coupled out of the text Case::to_toml and Case::to_json_string write while they hold their default; case_hashes_w48u::h1 and design_journal_f274::b_the_bytes_of_main ok in a full gate run with no test or record edited, baseline_hashes ok, and the tests of ADR 1109 ok.

> Follow-up: title "Feature registry: the transient/coupled interface keys of ADR 1109 in the conditions of mr_steady, mr_alg and mixing_plane"; deps F-126; acceptance: Every limit not stated here is registered in the ADR before the run. The registry entries mr_steady, mr_alg and mixing_plane name sources.<n>.transient_coupled and mixing_plane.transient_coupled in their conditions; the feature_registry tests ok with no record edited except those three entries.

## Answers of the maintainer (2026-12-16), third

Relayed by the lead the same day: Q4 taken at the recommendation (a), on the maintainer's standing instruction of
2026-11-26 (take the recommendation). The lead extends this brief's owned files by `rcfd-core`'s settings writer
(`crates/rcfd-core/src/settings.rs`) for this follow-up only; the branch is not merged until the default bytes are back.

## Amendment 3: the written text of the two keys (2026-12-16)

Status: **REGISTERED 2026-12-16, written before any code of this follow-up and before any run of its checks**, committed
alone. A follow-up of the miss of H1 under rule 13, in this ADR. It follows `docs/process/agent-rules.md`, version 6, and
the brief `docs/adr/briefs/f126-interfaces-transient-coupled.md`. Base: 77550ebea62eb545a97901fa8bf176917465cd17. Model:
Claude Opus 5.5.

Size (agent): done; 0; 0; 0; 30000

### What was read

`crates/rcfd-core/src/settings.rs`: `Schema` (lines 85-110, one struct literal, in `Schema::of`), `hash_omit_default`
(lines 175-180), `SettingsTree::to_json` and `to_json_string` (lines 549-557, both the data as held), `content_hash` and
`hash_view` (lines 559-566, 759-795). `crates/rcfd-api/src/case.rs` lines 330-338: `Case::to_toml` serialises
`tree.to_json()`, `Case::to_json_string` is `tree.to_json_string()`. `crates/rcfd-api/tests/case_hashes_w48u.rs`
lines 1-70 and 143-182: the text columns are compared with R0 after removing only the eight keys of `DEFAULT_KEYS`.
`hash_omit_default` is not exported by any schema writer (no use outside `settings.rs` but the builder calls), so a new
flag beside it moves no golden. The two keys are read only through `tree.get` (`sources.rs` lines 52-80,
`mixing_run.rs` line 48), and a case file without them parses to the default (every case of the base has neither).

The existing tests that compare or read written case text (`git grep -l -E "to_toml\(|to_json_string\(|tree\.to_json\("`
under `crates/*/tests`, 54 files): rcfd-api adapt_case_f342, case_facts_estimate_adr0812,
case_facts_estimate_files_adr0844, case_hashes_w48u, consistent_correctors_case_f301, consistent_defaults_case_f301,
cosim_case_f444, droplet_feedback_f326, erosion_presets_f254, exp_rot_pab, f295_seam_diffusivity, fan01_hub_mesh_w49r,
feature_registry_f1109, feature_registry_f1109_restore, feature_registry_f1110, feature_registry_f1140,
force_reports_moving_wall_f440, gradient_equations_f291, mesh_transform_w48u, particles_case, periodic_pairs_f1029,
physics_schema, planar_pair_defaults_f1147, rhie_chow_case_f443, rules_w19c, service_base_dir_w48j, sliding_case_f303,
sliding_planar_case_f729, sliding_sector_case_f711, sliding_sector_coincidence_f730, strong_coupling_case_f350,
tree_wiring_f259, turb_models, w48v_adaptive_correctors, wall_film_f253, wall_interaction_f254, wall_pressure_case_f358,
wall_pressure_defaults_flip; rcfd-cli duct_modes_f451, w19c_run_control; rcfd-mcp build_mesh_annulus_pipe_f1091,
build_mesh_f1088, build_mesh_same_transform_f1088, project_w48f, validate_case_corrected_f1032, validate_case_f1032,
validate_case_feature_rules_f1116; rcfd-post duct_modes_f333; rcfd-workspace build_mesh_solid_f1097, design_f274,
journal_f273, plans_record_f834, save_f270, series_plan_f834b. The journal and bytes-of-main records
(`git grep -l -E "bytes_of_main|record_of_main|journal"`) add: rcfd-mcp design_journal_f274 (row B), and rcfd-workspace
design_journal_f274, journal_f273, save_f270, new_case_f271, mesh_f272, feed_replay_f275 and the others that list. All of
them run in the registered gate; at 405cb430b only `case_hashes_w48u::h1` and `design_journal_f274::b_the_bytes_of_main`
failed among them.

### Design

A new schema flag `Schema::write_omit_default` (field `write_omit_default: bool`, default `false`), set on
`sources.<n>.transient_coupled` and `mixing_plane.transient_coupled` only. `SettingsTree::to_json` and `to_json_string`
leave out every object field with the flag while its value equals its default (the same walk as `hash_view`, through
objects, named collections and lists); with no flagged field in the schema they return the data exactly as before
(`self.data`, unchanged code path). A key at a non-default value is written. Since the settings column of H1 equals R0 with
the two keys omitted from the hash (run 49837578041), the data of every recorded case differs from the base's only by the
two keys at their default; leaving the same keys out of the written text gives the base's text, byte for byte.

### Checks

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| A3 | this amendment committed alone, before its code | alone, first | rule 1; rule 13 | as stated | exact | code verification |
| W1 | `case_hashes_w48u::h1_case_files_are_unchanged_against_the_base_record` in the registered gate run, unedited | ok | rule 3; tolerance table row 1 | ok | exact | unchanged default output |
| W2 | `design_journal_f274::b_the_bytes_of_main` in the registered gate run, unedited | ok | rule 3 | ok | exact | unchanged default output |
| W3 | `t12_written_text_of_the_two_keys` (new, in `f126_interfaces_transient_coupled.rs`): (i) the R5 case with an `mrf` source and a mixing-plane case, both without the keys, write no `transient_coupled` in TOML or JSON; (ii) with `sources.rotor.transient_coupled = true`, and separately `mixing_plane.transient_coupled = true`, the written TOML and JSON hold the key with `true`, and each text parses back to a case whose `tree.to_json()` and settings hash equal the case written; (iii) in (i) the written TOML still holds `corrector_control = "fixed"`, a hash-omitted key without the flag | all exact | rule 3; the lead's word | holds | exact | code verification |
| W4 | the written text of every case file at the base and at the head: a scratch example (in the scratch folder only) built on `git archive` copies of 862fa34c4 (the brief's commit, before the keys) and of the final head writes `Case::to_toml` and `Case::to_json_string` of every file under `cases/`, `example-projects/*/cases/`, `example-projects/*/meshes/` and `crates/*/tests/fixtures/` that loads; the two output trees are compared with `diff -r` | 0 files differ; same set of files | rule 3 | 0 | exact | unchanged default output |
| W5 | `baseline_hashes` in the registered gate run | ok | rule 3 | ok | exact | unchanged default output |
| G3 | the registered gate run (one, on the final head, `gate/f126-interfaces-transient-coupled`, windows-latest, 4 shards): every test of `f126_interfaces_transient_coupled.rs` ok but the two `*_known_miss` records, and its failed set holds no test outside base run 49646095945's four | as stated | the brief's rule | as stated | exact | unchanged default output |
| F3 | rustfmt `--check` of the touched files, clippy of rcfd-core, rcfd-fv and rcfd-api with `--all-targets -D warnings`, `roadmap_proposals.py check --start 1199`, `process_report.py --check` | clean; ok; only a generated file not current | rule 7 | clean | exact | code verification |

Expected failed set of the registered run, stated now: the base's four
(`sa_beam_opt_ins_default_f672_bits::b_m_the_record_of_main`, `feature_registry_f1112::z3c_solid_files_accepted_and_no_violation`,
`feature_registry_f1113::z3c_solid_files_accepted_and_no_violation`, `rcfd_workspace::view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn`).
If `write_new_f998::n3_negative_control_a_shared_plain_write_is_read_partially` or
`runner_w47b::s1_concurrency_never_exceeds_max_runs` fails, it is recorded as the timing control it is, with the evidence
of addenda 1 and 2 (their crates depend on `rcfd-core` through `rcfd-project`; this follow-up changes `rcfd-core`'s
settings writer, so the record also states whether either test reads written case text); any other failure outside the
base is this work's miss.

### Mutations

| Id | Mutation | Should be caught by |
| --- | --- | --- |
| X8 | the write omission drops a flagged key whatever its value (the comparison with the default removed) | W3 (ii) |
| X9 | the write omission applies to every `hash_omit_default` field instead of the flagged ones | W3 (iii) |

Run once each on a scratch copy of the final code, locally, against `t12_written_text_of_the_two_keys`.

### Decision rule

**Done** for this registered part if, in the registered run of this amendment, every row of the registration that is not a
`known_miss` record and every row of amendments 1 to 3 holds (H1 and G2 of amendments 1 and 2 are judged in this run, by
W1, W2 and G3), W4 holds, the defaults are bit-identical (K1, K2, H2, W5) and X1 to X9 are caught. Otherwise
**partial**. F-126 itself stays partial.

## Addendum 3: results of amendment 3 (2026-12-16)

The registered run of amendment 3 is gate run 49877914616 (`gate.yml`, windows-latest, 4 shards) on head
f6fc637a357f2b11a2c074a8976307fd43eef796, made once; conclusion failure. The gate branch was deleted after the run was read.

### Checks

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| A3 | amendment alone, before its code | committed alone before f6fc637a3 | met |
| W1 | `case_hashes_w48u::h1` ok, unedited | ok | met |
| W2 | `design_journal_f274::b_the_bytes_of_main` ok, unedited | ok | met |
| W3 | `t12_written_text_of_the_two_keys` exact | ok in the gate and locally (R5 and MPT) | met |
| W4 | 0 of the written texts differ, same set | 36 files, 26 load, 52 texts at base 862fa34c4 and at f6fc637a3; `diff -r` empty | met |
| W5 | `baseline_hashes` ok | `cavity_paths`, `heated_cavity_paths`, `shipped_cases` ok | met |
| G3 | failed set = the base's four | the base's four plus `mesh_transform_w48u::k3_the_json_schema_lists_the_optional_table`, `physics_schema::new_settings_round_trip_through_the_tree_toml_and_json_schema`, `rcfd-api` lib `schema::tests::defaults_validate_against_the_exported_json_schema` | **missed** |
| F3 | clean; ok; generated file only | rustfmt `--check` and clippy of rcfd-core, rcfd-fv, rcfd-api clean; the scripts as in the report | met |

Every test of `f126_interfaces_transient_coupled.rs` is ok in the gate (t1 to t12), the two `*_known_miss` records
ignored. H1 and G2 of amendments 1 and 2, judged in this run: H1 met (all nine tests ok), G2 missed as G3. The timing
controls `write_new_f998::n3` and `runner_w47b::s1` did not fail; neither crate uses `SettingsTree`.

### The failures outside the base

All three fail with `mixing_plane: missing required 'transient_coupled'`: each validates written settings data
(`SettingsTree::to_json`) against the exported JSON schema, and `Schema::to_json_schema`
(`crates/rcfd-core/src/settings.rs` lines 352-371) lists every non-optional object field in `required`, now including
the flagged key that the written data leaves out at its default. `sources.<n>.transient_coupled` is not met by them
(the default case has no source). **This work's miss.** The three are existing tests; no row of this work's tests fails,
so there is no live failing test of this work to turn into a `*_known_miss` record. The branch would add three failing
tests to main as it is.

### Mutations

| Id | Test | Result |
| --- | --- | --- |
| X8 (omission whatever the value) | t12 | caught by W3 (ii): the written TOML lacks `transient_coupled = true` |
| X9 (omission for every `hash_omit_default` field) | t12 | caught by W3 (iii): `corrector_control = "fixed"` not written |

X1 to X7 as in addenda 1 and 2.

### Deviations

* The first local run of t12 (before its commit and before the registered run) failed in the test's own set-up: its
  cases without the key were on pimple, which S1 refuses at parse. They were moved to simplec before the commit; the
  registration names no solver for (i) and no limit changed.

### Size

Actual (amendment 3): partial; 0; 0; 1; about 60 000 bytes read.

### Decision

**Partial** by amendment 3's rule: G3 missed (three existing schema tests fail on the flagged key). What holds: W1 to W5,
X8 and X9, every live check of the frame and the plane, and the default written text equal to the base's in every case
file.

## Open questions for the maintainer (addendum 3)

* **Q5**: the exported JSON schema requires the flagged key. (a) a follow-up under F-126 (rule 13) that leaves a
  `write_omit_default` field out of `required` in `Schema::to_json_schema` (the key is then optional in the written data,
  as it is by construction), registered with the three tests unedited and with the schema goldens unchanged against the
  base (the key is new since the base, so a golden that lists it already differs; that is to be checked first);
  (b) withdraw the write flag and take Q4 (b) instead (edit `DEFAULT_KEYS` of `case_hashes_w48u.rs` and re-record
  `design_journal_f274.tsv`, which needs the maintainer's word). Recommendation (a): three lines in the exporter, no test
  or record edited.

## For the lead: roadmap entries (addendum 3, replaces those above)

> Status: partial (F-126 stays partial).

> Note: ADR 1109, 2026-12-16, partial: the frozen rotor (MRF zone) runs on piso, pimple and coupled and the mixing plane on pimple and coupled, opt-in by sources.<n>.transient_coupled and mixing_plane.transient_coupled, every refusal kept and the default settings hashes and written text equal to the base's; Taylor-Couette within 7.7e-3 / 8.3e-3 V_i of the analytic (2e-2), the frame's effect 1.5e-3 V_i (1e-2), nine mutations caught; missed: the exported JSON schema requires mixing_plane.transient_coupled, which the written default leaves out (three schema tests, gate run 49877914616).

> Gap: The acceptance (a public compressor case reproducing pressure ratio and efficiency within published scatter) is not attempted. Also missing: MRF on the bladed FAN-01 passage, compressible mixed-out state, rothalpy, a downstream-velocity constraint; the exported JSON schema still requires the transient/coupled key of ADR 1109 that the written default omits (three schema tests fail), and the feature registry's conditions do not name the keys.

> Follow-up: title "F-126 follow-up (rule 13): the exported JSON schema leaves a write_omit_default key of ADR 1109 out of required"; deps F-126; acceptance: Every limit not stated here is registered in the ADR before the run. Schema::to_json_schema leaves a field with write_omit_default out of its parent's required list; mesh_transform_w48u::k3_the_json_schema_lists_the_optional_table, physics_schema::new_settings_round_trip_through_the_tree_toml_and_json_schema and schema::tests::defaults_validate_against_the_exported_json_schema ok in a full gate run with no test or record edited, the schema goldens unchanged against the base, baseline_hashes and the tests of ADR 1109 ok.

> Follow-up: title "Feature registry: the transient/coupled interface keys of ADR 1109 in the conditions of mr_steady, mr_alg and mixing_plane"; deps F-126; acceptance: Every limit not stated here is registered in the ADR before the run. The registry entries mr_steady, mr_alg and mixing_plane name sources.<n>.transient_coupled and mixing_plane.transient_coupled in their conditions; the feature_registry tests ok with no record edited except those three entries.

## Answers of the lead (2026-12-16), Q5

Q5 taken at the recommendation (a) by the lead, under the maintainer's standing instruction of 2026-11-26 (take the
recommended option); it edits no existing test or golden, so it is within that instruction. This is the lead's taking,
not the maintainer's word.

## Amendment 4: the exported JSON schema and the write flag (2026-12-16)

Status: **REGISTERED 2026-12-16, written before any code of this follow-up and before any run of its checks**, committed
alone. A follow-up of the miss of G3 under rule 13, in this ADR. It follows `docs/process/agent-rules.md`, version 6, and
the brief `docs/adr/briefs/f126-interfaces-transient-coupled.md`. Base: b1d32f536a2302e28ca0a6b93dbb4b8ab3fde35a. Model:
Claude Opus 5.5.

Size (agent): done; 0; 0; 0; 15000

### What was read

`crates/rcfd-core/src/settings.rs` lines 340-375 (`Schema::to_json_schema`: every non-command, non-optional field of an
object is pushed to `required`); `crates/rcfd-api/src/schema.rs` lines 2518-2530 (the lib test validates
`SettingsTree::to_json` of the defaults against the export). Exported schemas pinned in the repository: none. No tracked
file outside `crates/*/src`, this ADR and the proposal file contains `transient_coupled` (`git grep -l`), so no golden,
tool list, CLI help or schema page records either key; ADR 0730's byte-identity tests (`ui_byte_identity_adr0730.rs`,
`ui_metadata_adr0730.rs`, `ui_cli_adr0730.rs`) compare live exports of the same build, never a recording;
`case_schema_page.rs` checks tables and dotted keys of `docs/case-schema.md`, not `required`.

### Design

In `Schema::to_json_schema`, a field with `write_omit_default` is not pushed to its parent's `required` (it stays in
`properties`). A schema without the flag exports exactly as before. The written data then validates: the key is absent
at its default and, when set, present with a value its property accepts.

### Checks

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| A4 | this amendment committed alone, before its code | alone, first | rule 1; rule 13 | as stated | exact | code verification |
| S4 | `mesh_transform_w48u::k3_the_json_schema_lists_the_optional_table`, `physics_schema::new_settings_round_trip_through_the_tree_toml_and_json_schema`, rcfd-api lib `schema::tests::defaults_validate_against_the_exported_json_schema`, unedited: locally and in the registered gate run | ok | rule 3; the lead's word | ok | exact | unchanged default output |
| E4 | the exported case schema at base 862fa34c4 and at the final head: a scratch example (scratch folder only) on `git archive` copies writes `case_schema().to_json_schema()` as pretty JSON; from the head's export the two property nodes `properties.mixing_plane.properties.transient_coupled` and `properties.sources.additionalProperties.properties.transient_coupled` (or wherever the named item's properties are, named in the addendum) are removed; then the two texts are compared | byte-equal; the head's `required` lists hold neither key | rule 3 | equal | exact | unchanged default output |
| N4 | `t13_flagged_keys_are_not_required` (new, in `f126_interfaces_transient_coupled.rs`): in the export, `mixing_plane`'s and the source item's `required` lists hold no `transient_coupled`, both `properties` hold it, and a non-flagged key is still required (`mixing_plane`: every other non-optional field of the object; the source item: `type`); a case with either key `true` validates against the export (`validate_json_schema` of `tree.to_json()`) | all exact | rule 16 (negative control) | holds | exact | code verification |
| W1-W5 | as in amendment 3, again: h1 and design_journal b in the gate unedited; t12; W4 rerun at the final head against 862fa34c4; `baseline_hashes` in the gate | as in amendment 3 | amendment 3 | as there | exact | unchanged default output |
| G4 | the registered gate run (one, on the final head, `gate/f126-interfaces-transient-coupled`, windows-latest, 4 shards): every test of `f126_interfaces_transient_coupled.rs` ok but the two `*_known_miss` records; the failed set is base run 49646095945's four only. If `runner_w47b::s1_concurrency_never_exceeds_max_runs` appears, it is judged by the gate's attribution step and recorded so; any other failure outside the base is this work's miss | as stated | the brief's rule; the lead's word | as stated | exact | unchanged default output |
| F4 | rustfmt `--check` and clippy (`--all-targets -D warnings`) of rcfd-core, rcfd-fv, rcfd-api; `roadmap_proposals.py check --start 1199`; `process_report.py --check` | clean; ok; only a generated file not current | rule 7 | clean | exact | code verification |

If E4 shows any other difference, or any golden or pinned text would have to change, the work stops there and reports it
(not covered by the lead's taking).

### Mutations

| Id | Mutation | Should be caught by |
| --- | --- | --- |
| X10 | the fix removed (a flagged field pushed to `required` again) | the three tests of S4 and N4 |

Run once on a scratch copy of the final code, locally.

### Decision rule

**Done** for this registered part if, in the registered run of this amendment, every row of the registration that is not a
`known_miss` record and every row of amendments 1 to 4 holds (G2 and G3 judged by G4), E4 holds, the defaults are
bit-identical (K1, K2, H2, W5) and X1 to X10 are caught. Otherwise **partial**. F-126 itself stays partial.

## Addendum 4: results of amendment 4 (2026-12-16)

The registered run of amendment 4 is gate run 49909645235 (`gate.yml`, windows-latest, 4 shards) on head
4bee9784b4b67a498d72cf63d99aedd82d27b47e, made once; conclusion failure, by the base's tests only (shards 1-3 fail in the
step tests, shard 4 passes). The gate branch was deleted after the run was read.

### Checks

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| A4 | amendment alone, before its code | d8d8cb68e alone, before 4bee9784b | met |
| S4 | the three schema tests ok, unedited | `k3_the_json_schema_lists_the_optional_table`, `new_settings_round_trip_through_the_tree_toml_and_json_schema`, `schema::tests::defaults_validate_against_the_exported_json_schema` ok locally and in the gate | met |
| E4 | export byte-equal apart from the two keys | `case_schema().to_json_schema()` pretty-printed at 862fa34c4 and at 4bee9784b; with the two 5-line `transient_coupled` property blocks cut from the head's text (its lines 4197-4201 in `mixing_plane`, 8166-8170 in the source item, `additionalProperties` of `sources`), the texts are byte-equal (378 967 bytes); neither `required` list holds the key. No other exported-schema file or golden exists to differ | met |
| N4 | exact | `t13_flagged_keys_are_not_required` ok (gate and local): `mixing_plane` requires its other 11 fields, the source item `type`; both cases with the key validate | met |
| W1 | h1 ok, unedited | ok | met |
| W2 | design_journal b ok, unedited | ok | met |
| W3 | t12 exact | ok | met |
| W4 | 0 of the written texts differ | 26 cases, 52 texts at 862fa34c4 and at 4bee9784b; `diff -r` empty | met |
| W5 | `baseline_hashes` ok | three tests ok | met |
| G4 | failed set = the base's four | `sa_beam_opt_ins_default_f672_bits::b_m_the_record_of_main`, `feature_registry_f1112::z3c_...`, `feature_registry_f1113::z3c_...`, `rcfd_workspace::view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn`; nothing else. The flaky `runner_w47b::s1`, `w49j_warnings::ls_cli_sv301_comes_from_the_settled_step` and the control `write_new_f998::n3` are ok | met |
| F4 | clean; ok; generated file only | rustfmt `--check` and clippy (`--all-targets -D warnings`) of rcfd-core, rcfd-fv, rcfd-api clean; the scripts as in the report | met |

All tests of `f126_interfaces_transient_coupled.rs` are ok in the gate (t1 to t13), the two `*_known_miss` records
ignored. The nine settings-hash tests of H1 are ok, so H1 holds; G2 and G3 are met by G4.

### Mutations

| Id | Test | Result |
| --- | --- | --- |
| X10 (the fix removed) | the three S4 tests, t13 | caught by all four: `mixing_plane: missing required 'transient_coupled'`; t13 at "N4 mixing_plane required" |

X1 to X9 as in addenda 1 to 3: all ten caught.

### Size

Actual (amendment 4): done; 0; 0; 0; about 40 000 bytes read.

### Decision

**Done** for this registered part by amendment 4's rule: every row that is not a `known_miss` record holds in run
49909645235, E4 holds, the defaults are bit-identical (K1, K2, H2, W5, and the written text W4) and X1 to X10 are
caught. The two `*_known_miss` records (T4 (c), T6 (c) against SIMPLEC, a set-up defect diagnosed in addendum 1) stay
as records by the maintainer's answer. The brief's own rule asked for no amendment; amendments 2 to 4 replaced it at
the lead's and maintainer's word, which the lead weighs at the merge. F-126 itself stays partial.

## For the lead: roadmap entries (addendum 4, replaces those above)

> Status: partial (F-126 stays partial).

> Note: ADR 1109, 2026-12-16, done for its part: the frozen rotor (MRF zone) runs on piso, pimple and coupled and the mixing plane on pimple and coupled, opt-in by sources.<n>.transient_coupled and mixing_plane.transient_coupled; every refusal kept and the default settings hashes, written text and exported schema equal to the base's; Taylor-Couette within 7.7e-3 / 8.3e-3 V_i of the analytic (2e-2), the frame's effect 1.5e-3 V_i (1e-2), ten mutations caught, gate run 49909645235 failing only the base's tests; the SIMPLEC comparison is a known-miss record.

> Gap: The acceptance (a public compressor case reproducing pressure ratio and efficiency within published scatter) is not attempted. Also missing: MRF on the bladed FAN-01 passage, compressible mixed-out state, rothalpy, a downstream-velocity constraint; the feature registry's conditions do not name the transient/coupled keys of ADR 1109.

> Follow-up: title "Feature registry: the transient/coupled interface keys of ADR 1109 in the conditions of mr_steady, mr_alg and mixing_plane"; deps F-126; acceptance: Every limit not stated here is registered in the ADR before the run. The registry entries mr_steady, mr_alg and mixing_plane name sources.<n>.transient_coupled and mixing_plane.transient_coupled in their conditions; the feature_registry tests ok with no record edited except those three entries.

## Amendment 5: merge of main and the Studio capability inventory (2026-12-17)

Status: **REGISTERED 2026-12-17, written before the regeneration it covers and before any run of its checks**, committed
alone. Base: the merge of origin/main 1882df0c93bcfbb2cbebab83b0778e649761942a into this branch (96ae4ffcf). Rules:
`docs/process/agent-rules.md`, version 6. Model: Claude Opus 5.5.

The lead's word of 2026-12-17: the maintainer gave a standing yes that day for additive Studio inventory rows and appended
enum values. Under it, `apps/studio-web/capabilities/inventory.json` (and the report
`docs/studio-coverage.md` that the same script writes from it) is regenerated with `npm run capabilities`, `RCFD_BIN`
pinned to this branch's release build (`cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp`), and committed
alone.

The merge had one conflict, in `crates/rcfd-fv/src/coupled.rs`: main added `segregated` (F-1130, ADR 1097) beside this
work's `conv_flux_offset`. Both fields are kept; the momentum convection and main's `lag_boundary_inflow` (which corrects
that same convection term) take `phi_conv`, which is `self.phi` when no offset is set, so every case without the key is
unchanged.

### Checks

| Id | Check | Limit | Source of the limit | Kind |
| --- | --- | --- | --- | --- |
| I1 | the diff of `inventory.json` against the merge commit | additive only: this work's rows for the two keys and the counts that follow from them; no row removed, renamed or retyped. Otherwise stop and report, nothing committed | the maintainer's standing yes of 2026-12-17 | unchanged default output |
| I2 | `mesh_interfaces_f1030`, `sliding_named_interface_f1031`, `f126_interfaces_transient_coupled` and `baseline_hashes` (rcfd-api, release, local) | ok (known_miss records ignored) | rule 3; the lead's word | unchanged default output |
| I3 | `git apply --check` of every tracked `*.mutation.patch` | every one applies | rule 16 | code verification |
| I4 | rustfmt `--check` of the touched crates | clean | rule 7 | code verification |

No hosted gate is made for this amendment (a data file only, by the lead's word).

## Addendum 5: results of amendment 5 (2026-12-17)

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| I1 | additive only | `inventory.json`: two rows added (`case:mixing_plane.transient_coupled`, `case:sources.*.transient_coupled`, both `case_key`, `boolean`), `case_key` 967 to 969, `total` 1403 to 1405; nothing removed, renamed or retyped. `docs/studio-coverage.md`: the same counts and the section counts `mixing_plane` 11 to 12, `sources` 29 to 30. Written from this branch's release `rcfd` at 900d48bb0; committed alone as 3b5a96213 | met |
| I2 | ok | `mesh_interfaces_f1030` 10 ok (1 earlier ignored record), `sliding_named_interface_f1031` 8 ok (2), `f126_interfaces_transient_coupled` 13 ok (the 2 known-miss records), `baseline_hashes` 3 ok (1), release, local | met |
| I3 | every tracked patch applies | 314 patches; 312 apply. `apps/studio-web/tests/e2e/canvas-f1150.spec.mutation.patch` (`Canvas.tsx`) and `crates/rcfd-fv/tests/overset_fingerprints_adr0748.mutation.patch` (`overset.rs`) do not apply, and fail the same way on a `git archive` of origin/main 1882df0c9; this work touches neither file. This work's own patch applies | met for this work; the two are main's |
| I4 | clean | `python scripts/fmt_check.py` for rcfd-core, rcfd-fv and rcfd-api: exit 0 | met |

Decision unchanged: done for the registered part by amendment 4's rule; F-126 stays partial.
