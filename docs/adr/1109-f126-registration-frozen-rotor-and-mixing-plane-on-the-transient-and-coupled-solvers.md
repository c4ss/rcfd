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
