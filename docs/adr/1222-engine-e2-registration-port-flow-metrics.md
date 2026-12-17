# ADR 1222: candidate E2 of ADR 1220 registration: port-flow metrics (discharge and flow coefficients, tumble and swirl ratio)

Status: REGISTERED 2026-12-16, written before any code of candidate E2 of ADR 1220 and before any run of its checks.

Brief: [docs/adr/briefs/engine-e2-port-flow-metrics.md](briefs/engine-e2-port-flow-metrics.md). Rules:
[docs/process/agent-rules.md](../process/agent-rules.md), version 6. Model: Claude Opus 5.5 (`claude-opus-5-5`). Branch
`engine-e2-port-flow-metrics`, base B = fb0aead18 (the brief's commit; it contains origin/main 5e699d995). Scratch
folder: `E:/projects/cfd/w49i-work/engine-e2-port-flow-metrics-scratch` (S). The item has no F-number yet; it is
cited as "candidate E2 of ADR 1220" until the lead gives one. The work was started by the maintainer's "yes, start the
three stage-1 engine items" (2026-12-16), relayed by the lead; that answers none of ADR 1220's open questions.

The acceptance, from [ADR 1220](1220-engine-milestone-scoping-record.md) (stage 1, E2), in clauses: (a1) Cd by the
compressible orifice form (Thobois report, Eq. 1); (a2) Cf and Cd by the incompressible form (Theodorakakos 2024,
Eq. 1); (a3) tumble ratio and (a4) swirl ratio about a given axis through a given centre, from cell fields; each equal
to its closed form on manufactured fields (uniform flow through a known area; solid-body rotation about the axis) to
1e-12 relative.

## What was read

- AGENTS.md, the rules (version 6), the brief and ADR 1220, in full; `crates/rcfd-post/src/turbo.rs` in full;
  `crates/rcfd-post/src/lib.rs`; `crates/rcfd-post/src/integrals.rs` lines 1 to 80 (`patch_area`, `volume_flux`,
  `mass_flux`; face area vectors point out of the domain); `rcfd_mesh::gen::box_mesh` (patches `xmin` ... `zmax`);
  `docs/process/tolerances.md`.
- **Thobois, Rymer, Soulères, Poinsot, Van den Heuvel**, "Large-Eddy Simulation for the Prediction of Aerodynamics in
  IC Engines", Int. J. Vehicle Design (2005), CERFACS report TR/CFD/05/92,
  `https://cerfacs.fr/~cfdbib/repository/TR_CFD_05_92.pdf`, fetched, page 3 rendered and read. Eq. 1 (p. 3, section 2):
  `C_D = (mdot / A_R) (sqrt(R_g T_0) / p_0) (p_0 / p_T)^(1/gamma) { (2 gamma / (gamma - 1)) [1 - (p_T / p_0)^((gamma-1)/gamma)] }^(-1/2)`.
  Nomenclature (p. 1 to 2): `A_R` "Reference area based on the inner seat diameter", `p_0` "Upstream stagnation
  pressure", `p_T` "Total pressure", `T_0` "Upstream stagnation temperature", `R_g` perfect gas constant, `mdot` mass
  flow rate. The brief and ADR 1220 call this "Eq. 1, p. 2"; it is on p. 3 of the report as fetched. Not a vendor
  document (a journal paper's report, CERFACS).
- **Theodorakakos, A.**, "Numerical Simulation and Comparison of Different Steady-State Tumble Measuring Configurations
  for Internal Combustion Engines", Computation 2024, 12(7), 138, doi:10.3390/computation12070138, CC BY 4.0 (stated on
  the article page), fetched as HTML and as PDF, page 3 rendered and read. Eq. 1 (section 2): `C_f = Qdot / (A_in.seat V_o)`,
  `C_d = Qdot / (A_v V_o)`; "Qdot is the air volume flow rate", "A_in.seat is the inner seat area of the valve, A_v is the
  orifice area between the valve head and the valve seat area, and V_o is the velocity head (sqrt(2 Delta P / rho))".
  Its Eq. 2 (Ricardo rig tumble number from a measured torque) and Eq. 3 (FEV paddle) are rig numbers, not field
  integrals, and are not implemented.
- **Danciu, Giannakopoulos, Bode, Frouzakis**, "Analysis of In-cylinder Flow Structures and Turbulence in a Laboratory
  Scale Engine using Direct Numerical Simulations", arXiv:2502.16356v2 (CC BY-NC-SA 4.0; only the definition is used,
  no text or data copied), fetched and read, section III.1: Eq. 1 `TR_i = omega_i / omega_cs`, Eq. 2
  `omega_i = L_i / I_i`, "omega_i is the angular velocity of the solid-body flow rotating around the center of mass in
  the i-direction", "omega_cs is the angular velocity of the engine crankshaft", "L_i and I_i represent the angular
  momentum and the moment of inertia with respect to the center of mass in the i-direction". The paper gives no
  discrete form; the cell sums below are the first-principles discretisation of `L_i` and `I_i` (rigid-body
  mechanics). Swirl is the same ratio about the cylinder axis, tumble about an axis normal to it (the paper and
  ADR 1220's "about a given axis"). ADR 1221 (E1, which reads a tumble definition) is not merged; if it fixes a
  different definition, this one is reconciled by a later amendment, not by an edit.
- The base gate run for the registered run (brief, task 4): the latest completed Windows gate of main at or before B is
  **run 49802544622** (main, c7260ba40, 2026-12-16 13:00 UTC, conclusion failure); its four `gate-windows-latest-*`
  artifacts were downloaded to S/base and their `test.log` files read by S/failed.py. Its failed tests, five:
  `feature_registry_f1112::z3c_solid_files_accepted_and_no_violation`,
  `feature_registry_f1113::z3c_solid_files_accepted_and_no_violation`,
  `sa_beam_opt_ins_default_f672_bits::b_m_the_record_of_main`,
  the unit test `view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn`,
  `write_new_f998::n3_negative_control_a_shared_plain_write_is_read_partially`.

## Design

One new module `crates/rcfd-post/src/port_flow.rs` and one line `pub mod port_flow;` in `crates/rcfd-post/src/lib.rs`.
Nothing existing calls it (rule 3: opt-in). No new crate, no unsafe code. Each function refuses non-finite input and
the cases below with `Error::Other`.

1. `discharge_coefficient_compressible(mdot, a_ref, r_gas, t0, p0, p_t, gamma) -> Result<f64>`: Thobois Eq. 1 as
   written above. Refuses `mdot`, `a_ref`, `r_gas`, `t0`, `p0`, `p_t` not positive, `gamma <= 1`, and `p_t >= p0` (no
   pressure loss; the bracket is zero or negative). The formula is not limited at choking (not covered).
2. `flow_coefficients_incompressible(q, a_inner_seat, a_valve, dp, rho) -> Result<FlowCoefficients>` with fields
   `cf`, `cd` and `v0`: Theodorakakos Eq. 1, `v0 = sqrt(2 dp / rho)`. Refuses `q`, areas, `dp`, `rho` not positive.
3. `rotation_ratio(mesh, rho, u, centre, axis, omega_ref) -> Result<f64>`: with `a` the unit axis, `r_c = x_c - centre`
   for the cell centres `x_c` and the cell volumes `V_c` of `mesh`, `m_c = rho_c V_c`,
   `L = sum m_c ((r_c x u_c) . a)`, `I = sum m_c |r_c - (r_c . a) a|^2`, result `(L / I) / omega_ref`. Swirl ratio:
   `axis` the cylinder axis; tumble ratio: an axis normal to it (Danciu et al. Eq. 1 and 2). For a solid-body rotation
   `u = Omega a x r + V a` the sum gives `L = Omega I` term by term, so the ratio is `Omega / omega_ref` on any mesh, to
   rounding (the closed form of (a3) and (a4)). Refuses `rho` or `u` of a length other than the cell count, a zero
   axis, `omega_ref == 0`, a non-positive density, and `I == 0` (all cells on the axis). The centre is the caller's
   (the paper uses the centre of mass; see "Not covered").

## Checks (rule 14)

New test file `crates/rcfd-post/tests/port_flow_e2.rs` (header: ADR 1222, candidate E2 of ADR 1220). Fields are
manufactured on `box_mesh([6, 5, 4], [0.09, 0.05, 0.04], Uniform)` (mesh M). Relative error is `|x - x_ref| / |x_ref|`.
The limit 1e-12 has two sources: the acceptance of the item ("to 1e-12 relative") and the tolerance-table row "Same
discrete problem by two routes ... `<= 1e-12` where only rounding separates the two"
([tolerances.md](../process/tolerances.md)); each closed form below is exact for the discrete sums, so only rounding
separates them. Estimate: about 1e-15 (a few dozen rounded operations); margin 1e-12 / 1e-15 = 1000.

| Id | Clause | Check (test in `port_flow_e2.rs`) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1 | a1 | `c1_compressible_cd_of_uniform_isentropic_flow_equals_the_area_ratio`: air, `R_g = 287`, `gamma = 1.4`, `T_0 = 300 K`, `p_0 = 101325 Pa`, `p_T = 0.95 p_0`; the isentropic state at `p_T` by a second route (`rho_0 = p_0/(R_g T_0)`, `rho_T = rho_0 (p_T/p_0)^(1/gamma)`, `u_T = sqrt(2 c_p T_0 (1 - (p_T/p_0)^((gamma-1)/gamma)))`, `c_p = gamma R_g/(gamma-1)`); uniform `u = (u_T, 0, 0)` on M, face fluxes `phi_f = u . S_f`, `mdot = rho_T * volume_flux(xmax)`; `A_R = patch_area(xmax) / 0.7`; Cd equals 0.7; repeated at `p_T = 0.6 p_0` | relative error `<= 1e-12` | acceptance; tolerances.md row 2 | 1e-15 | 1000 | code verification |
| C2 | a2 | `c2_incompressible_cf_and_cd_of_uniform_flow_equal_their_closed_forms`: `rho = 1.2`, `dp = 2500 Pa`, uniform `u = (0.55 v0, 0, 0)` with `v0 = sqrt(2 dp/rho)` computed in the test; `q = volume_flux(xmax)`; `A_v = patch_area(xmax)`, `A_in.seat = 1.6 A_v`; Cd equals 0.55, Cf equals 0.55/1.6, `v0` equal | relative error `<= 1e-12` each | acceptance; tolerances.md row 2 | 1e-15 | 1000 | code verification |
| T1 | a3 | `t1_tumble_ratio_of_solid_body_rotation_equals_the_speed_ratio`: on M, `rho_c = 1.1 + 4 x + 3 y z` (variable), centre `(0.04, 0.03, 0.015)`, tumble axis `y`, `u = Omega a x r + V a` with `Omega = 250 rad/s`, `V = 3 m/s`, `omega_ref = 157.08 rad/s` (1500 rpm); ratio equals `Omega / omega_ref`; repeated on the oblique axis `(1, 2, 0.5)` normalised in the library | relative error `<= 1e-12` each | acceptance; tolerances.md row 2 | 1e-15 | 1000 | code verification |
| S1 | a4 | `s1_swirl_ratio_of_solid_body_rotation_equals_the_speed_ratio`: as T1 with the cylinder axis `z` and `Omega = -400 rad/s` (sense kept) | relative error `<= 1e-12` | acceptance; tolerances.md row 2 | 1e-15 | 1000 | code verification |
| N1 | a3, a4 | `n1_negative_controls`: (i) with uniform density 1.2 and the centre at the box centre `(0.045, 0.025, 0.02)`, the swirl ratio (axis `z`) of a pure tumble field (axis `y`, `Omega = 250`, `V = 0`) has absolute value `<= 1e-12 Omega/omega_ref` (closed form `Omega sum m r_y r_z / I_z`, zero by the mirror symmetry of M about the centre); (ii) C1's Cd evaluated with `gamma = 1.3` differs from 0.7 by at least 1e-3 relative; (iii) T1's ratio with the centre moved by `(0, 0, 0.01)` and `V = 3` along `x` (a translation normal to the axis) differs from `Omega/omega_ref` by at least 1e-3 relative (the centre matters) | as stated | the row of the check controlled (tolerances.md, note on negative controls) | (i) 1e-16; (ii) about 3e-2; (iii) about 1e-1 | 1e4; 30; 100 | code verification |
| R1 | refusals | `r1_library_refusals`: each refusal of "Design" by a library call returns `Err`: `p_t >= p0`, `gamma = 1`, `a_ref = 0`, `dp = 0`, `rho = -1`, `q = NaN`, `rho` slice one short, zero axis, `omega_ref = 0`, a negative cell density, all cells on the axis (`I = 0`, a one-cell-wide mesh whose centres lie on the axis) | `Err` each | the brief ("a refusal ... is tested where it happens") | as stated | exact | code verification |
| D1 | defaults | `git diff --name-status fb0aead18 <head>`: only `crates/rcfd-post/src/port_flow.rs` (A), `crates/rcfd-post/src/lib.rs` (M, one added line), `crates/rcfd-post/tests/port_flow_e2.rs` and `port_flow_e2.mutation.patch` (A), this ADR (A, then M by appended addenda only) | as stated | rule 3; the brief's owned files | as stated | exact | unchanged default output |
| G1 | all | the registered run: one full gate on GitHub on the final head (`gate.yml`, `os=windows-latest`, `shards=4`, branch `gate/engine-e2-port-flow-metrics`): every test of `port_flow_e2` in its test log as `ok`, and its set of failed tests holds no test that is not failed in base run 49802544622 (the five above) | as stated | the brief, task 4 | met | exact | unchanged default output |
| L1 | rule 7 | `cargo fmt -p rcfd-post --check`; `cargo clippy -p rcfd-post --all-targets -- -D warnings`; `cargo test --release -p rcfd-post --lib`; `cargo test --release -p rcfd-post --test port_flow_e2` (local, CARGO_BUILD_JOBS=2, own target) | exit 0 each | rule 7 | exit 0 | exact | code verification |
| P1 | rule 7 | `python scripts/process_report.py --check` in the worktree | only generated files not current | rule 7 | `docs/adr/index.md` only | exact | code verification |

No check of kind validation: the acceptance claims no agreement with a measured case (that is E4).

## Negative controls and mutations (rule 16)

Negative controls: N1 above. Mutations, each applied to a `git archive` copy of the head under S and run against the one
test named, once each, with the target folder under S:

| Id | Mutation | Must be caught by |
|---|---|---|
| M1 | Eq. 1: exponent `1/gamma` of `p0/p_t` replaced by `(gamma-1)/gamma` | C1 |
| M2 | `v0 = 2 dp / rho` (the root dropped) | C2 |
| M3 | `I` uses `|r_c|^2` in place of the squared distance from the axis | T1 (committed as `crates/rcfd-post/tests/port_flow_e2.mutation.patch`, first line `# expect-fail: cargo test --release -p rcfd-post --target-dir target/mutation --test port_flow_e2 t1_`) |
| M4 | the density dropped from `L` (kept in `I`) | T1 |
| M5 | the refusal of `p_t >= p0` removed | R1 |

## Size (rule 17)

Size (agent): done; 0; 0; 0; 110000

(Expected outcome done; no further registration; no heavy run on the shared machine; no question that rule 6 leaves
open is expected; about 110 000 bytes read: the brief's 84 426 and the sources and files listed above.)

## Decision rule

Done if every clause (C1, C2, T1, S1) holds in the registered run G1 with no amendment, the defaults are bit-identical
(D1, and G1 shows no new failure) and each mutation M1 to M5 is caught; partial otherwise. A miss is recorded as a
miss with its number (rule 2).

## Not covered

- No case-tree wiring and no report type (that is E5); no golden or schema change.
- The centre of mass is not computed by the library; the caller gives the centre (the acceptance says "through a given
  centre"). Danciu et al. use the centre of mass; a caller computes it from the same cell sums.
- Eq. 1 of Thobois is evaluated as written, also beyond the critical pressure ratio, where the orifice form no longer
  describes a choked flow; the library does not refuse it.
- The rig numbers of Theodorakakos Eq. 2 and Eq. 3 (Ricardo torque, FEV paddle) are not implemented.
- No validation against a measured Cd (E4).

## Amendment 1 (2026-12-16): the refusal of a zero moment of inertia is relative

Written after a local run of the new test file (rule 7, L1; not the registered run G1) and before any further run.
Measured in that run, at the uncommitted first code: C1 1.586e-16 and 4.758e-16, C2 2.0e-16, 1.6e-16 and 0, T1
1.395e-16 on both axes, S1 3.488e-16 (all against 1e-12, met); N1 (i) 6.4e-18 against 1.6e-12, (ii) 2.118e-3 against
at least 1e-3, (iii) 1.290e-1 against at least 1e-3 (met). R1 failed at its last sub-check "I = 0": on the one-column
mesh the computed cell centres lie on the axis only to rounding, so `I` was a positive number of rounding size and the
library's refusal `I == 0` ("Design", item 3) did not fire.

Diagnosis: the design, not the test. A charge whose cells lie on the axis has `I` equal to zero only in exact
arithmetic; in floating point the squared distance from the axis is resolved to about `(1e-16 |r|)^2`.

Correction, fixed before any further run: `rotation_ratio` refuses `I <= 1e-20 sum m_c |r_c|^2`, that is a charge
whose mass-weighted distance from the axis is below 1e-10 of its distance from the centre (a margin of 1e12 over the
squared rounding of 1e-32 relative, and 1e20 below any real charge, for which the ratio is of order 1). The test R1 and
every limit are unchanged; no other check is affected (in C1 to N1 the ratio `I / sum m |r|^2` is of order 0.1 to 1).
The registered run G1 is still to be made once, on the final head.

## Addendum 1: results (2026-12-17)

Head of the run: e19dccceb. Registered run G1: gate run 49916582241 (`gate.yml`, windows-latest, 4 shards, branch
`gate/engine-e2-port-flow-metrics`, deleted from origin after it was read), conclusion success. Its four test logs
were read by S/failed.py: **0 failed tests** (base run 49802544622: 5, listed above), and all six tests of
`port_flow_e2` are `ok`. The numbers below are those of the local release run at the same code (the gate logs do not
print with `--nocapture`); the gate shows the same tests passing.

| Id | Limit | Measured | Met |
|---|---|---|---|
| C1 | `<= 1e-12` rel | 1.586e-16 (`p_T = 0.95 p_0`), 4.758e-16 (`0.6 p_0`); gate ok | met |
| C2 | `<= 1e-12` rel each | Cd 2.0e-16, Cf 1.6e-16, `v0` 0; gate ok | met |
| T1 | `<= 1e-12` rel each | 1.395e-16 (axis `y`), 1.395e-16 (oblique); gate ok | met |
| S1 | `<= 1e-12` rel | 3.488e-16; gate ok | met |
| N1 | (i) `<= 1.592e-12`; (ii), (iii) `>= 1e-3` | (i) 6.4e-18; (ii) 2.118e-3; (iii) 1.290e-1; gate ok | met |
| R1 | `Err` each | all `Err` (after amendment 1; the first local run failed its "I = 0" sub-check, see amendment 1); gate ok | met |
| D1 | owned files only | `git diff --name-status fb0aead18 e19dccceb`: `crates/rcfd-post/src/lib.rs` M (one line), `port_flow.rs`, `port_flow_e2.rs`, `port_flow_e2.mutation.patch`, this ADR A | met |
| G1 | new tests ok; no failure outside the base set | 6 of 6 ok; 0 failed | met |
| L1 | exit 0 each | fmt clean; clippy `-p rcfd-post --all-targets -D warnings` clean; `--lib` 31 passed; `port_flow_e2` 6 passed | met |
| P1 | generated files only | 1 failure: `docs/adr/index.md` not current (left to the lead, rule 9) | met |

Mutations (each once on a `git archive` copy of 601e39082 under S, log S/mutations.log): M1 caught by C1 (relative
error 2.174e-2), M2 by C2 (0.985), M3 by T1 (2.089e-1; committed as `port_flow_e2.mutation.patch`), M4 by T1
(2.385e-1), M5 by R1. All five caught.

Deviations: amendment 1 (the zero-inertia refusal made relative, before any further run; no limit or test changed).
The Thobois equation is on p. 3 of the fetched report, not p. 2. Not run: `baseline_hashes` locally (no shared solver
file touched; the gate ran it).

**The tumble measure against Theodorakakos 2024 Eq. 4 to 6** (p. 7 of the PDF, read in this conversation on
2026-12-17 after the lead named it; ADR 1221 on its branch records the same point). Eq. 5 is
`L_Y = sum m_n [(z_n - z_cm) u_n - (x_n - x_cm) w_n]`, which is `((x_n - c) x u_n) . e_y`, the `L` of this module for
`a = e_y`. Eq. 6 is printed `I_Y = sum m_n [(z_n - z_cm)^2 - (x_n - x_cm)^2]`; the moment of inertia about `y` is the
sum of the squares, `sum m_n [(z_n - z_cm)^2 + (x_n - x_cm)^2]`. This module uses `|r - (r . a) a|^2`, which for
`a = e_y` is that corrected form with the plus sign, and T1 (solid-body rotation, error 1.4e-16) would fail with the
minus sign as printed. So the measure agrees with the corrected Eq. 6, not with the printed one. No code was changed.

Size (agent, actual): partial; 0; 0; 1; 140000

Decision by the registered rule: **partial**. Every clause holds in G1, the defaults are bit-identical (D1, G1 with no
new failure) and every mutation is caught, but the rule asks for "no amendment" and amendment 1 exists. It changed a
refusal of the design, not a clause, check or limit.

## Open questions for the maintainer

1. Does an amendment that changes only a refusal criterion, and no clause, check or limit, count against "done" under
   this ADR's rule? (a) Yes: partial, by the letter of the rule; (b) no: done, since every clause held unamended.
   Recommended: (a), the registered rule as written; the clauses need no further work, so a later answer (b) would
   only change the status. Not taken under rule 6: it decides the item's status.

## For the lead: roadmap entries

> Status proposed: done if the maintainer answers open question 1 with (b); partial otherwise.

> Note: ADR 1222, 2026-12-17, partial pending question 1: Cd (Thobois Eq. 1), Cf and Cd (Theodorakakos Eq. 1) and the tumble and swirl ratio (Danciu et al. Eq. 1 and 2; Theodorakakos Eq. 5 and corrected Eq. 6) in `rcfd_post::port_flow` equal their closed forms on manufactured fields to 5e-16 or better in gate run 49916582241, every mutation caught; one amendment made the zero-inertia refusal relative.

> Gap: no clause is missing; the registered rule's "no amendment" is not met (amendment 1 changed only the zero-inertia refusal). The metrics are library only (case tree is E5).

No proposal file is written: the item has no F-number yet (brief). E5 (the case-tree wiring) already carries the
follow-up of this work.
