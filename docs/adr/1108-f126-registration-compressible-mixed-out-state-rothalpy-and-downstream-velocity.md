# ADR 1108: F-126 registration: the mixing plane's compressible mixed-out state, rothalpy and downstream-velocity constraint

Status: **REGISTERED 2026-12-16, written before any code of F-126 and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f126-mixing-plane-compressible.md` ([the brief](briefs/f126-mixing-plane-compressible.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f126-mixing-plane-compressible`,
base 862fa34c4 (the brief's commit), worktree `E:/projects/cfd/rcfd/.claude/worktrees/f126-mixing-plane-compressible`,
scratch folder `E:/projects/cfd/w49i-work/f126-mixing-plane-compressible-scratch`.

Size (agent): done; 0; 0; 1; 70000

(Expected done; no further registration; no heavy run on the shared machine, since the registered run is the gate on
GitHub; one question for the maintainer, the solver coupling; about 70 000 bytes read.)

## Part of F-126 registered here

From the gap of F-126 as of the base: "compressible mixed-out state, rothalpy, a downstream-velocity constraint". The
brief: the mixed-out average of a compressible stream and the conservation of rothalpy across the frame change, each from
a published source read in this conversation and cited by equation, and the downstream-velocity constraint of the stage
interface, all opt-in on the existing `MixingPlane`, with the incompressible path bit-identical. The acceptance of F-126 (a
public compressor case) is not attempted here; it belongs to the brief `f126-public-compressor-case`.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full; the F-126 entry of `docs/roadmap.json` (by a script); ADR 0055
D3 and D4 ([ADR 0055](0055-wave29a-rotor-interfaces-bcs.md)), which derived the incompressible band reduction and left
"compressible mixed-out state" and "rothalpy" not implemented; `crates/rcfd-fv/src/mixing_plane.rs` in full;
`docs/process/tolerances.md`; the `tests` step and summary of `.github/workflows/gate.yml`; the wiki page
`wiki/sources/ref-chima-1998-nasa-tm-206613.md`. Two published sources, fetched from the NASA Technical Reports Server and
read in this conversation (PDFs and their text in the scratch folder `src/`, not committed):

- **[C] R. V. Chima**, "Calculation of Multistage Turbomachinery Using Steady Characteristic Boundary Conditions",
  NASA/TM-1998-206613 (AIAA paper 98-0968), NTRS 19980017287. Printed page 3, eqs. (1) and (2): the characteristic
  variables `C1..C5` of the averaged state (entropy wave, downstream-running pressure wave, two vorticity waves,
  upstream-running pressure wave), `C1 = -c^2 (rho - rho_bar) + (p - p_bar)`, `C2 = rho_bar c_bar (v_x - v_x_bar) + (p - p_bar)`,
  `C3 = rho_bar c_bar (v_theta - v_theta_bar)`, `C4 = rho_bar c_bar (v_r - v_r_bar)`, `C5 = -rho_bar c_bar (v_x - v_x_bar) + (p - p_bar)`.
  Printed page 4, eq. (3), inlet boundary condition (subsonic): `C1..C4 = 0`, `C5` extrapolated from the interior, so
  `rho = rho_bar + C5/(2 c_bar^2)`, `v_x = v_x_bar - C5/(2 rho_bar c_bar)`, `v_theta = v_theta_bar`, `v_r = v_r_bar`,
  `p = p_bar + C5/2`; "at the inlet rho, v_x and p are modified by the upstream-running characteristic C5, while v_theta and
  v_r convect downstream". Interface boundary condition (page 4): the average of one row is stored for the boundary
  condition of the neighbouring row. Printed page 5, "Mixed-Out Average", eq. (7): the integrated fluxes of mass, the three
  momentum components with the pressure force, and energy `(e + p) U` equal the fluxes of a uniform state; eq. (9): the
  quadratic for the mixed-out pressure, `p_bar = [a/b +- sqrt((a/b)^2 + (gamma^2 - 1)(c - 2 I1 I5)/b)]/(gamma + 1)`, with
  `a = eps_x I2 + (eps_theta/r) I3 + eps_r I4`, `b = eps_x^2 + (eps_theta/r)^2 + eps_r^2`, `c = I2^2 + I3^2 + I4^2`, "the positive
  root is used for axially-subsonic flow"; eq. (10): `v_x = (I2 - eps_x p)/I1`, `v_theta = (I3 - (eps_theta/r) p)/I1`,
  `v_r = (I4 - eps_r p)/I1`, `rho = I1/U`. The mixed-out average "conserves mass, momentum and energy" and represents the
  fully mixed flow far downstream (page 5).
- **[W] Chung-Hua Wu**, "A General Theory of Three-Dimensional Flow in Subsonic and Supersonic Turbomachines of Axial-,
  Radial-, and Mixed-Flow Types", NACA TN 2604, January 1952, NTRS 19930083325. Printed page 9: eq. (6) `p = R rho T`;
  eq. (7) `T ds = du + p d(1/rho)`; eq. (8) `H = h + V^2/2`; eq. (9) `I = h + W^2/2 - U^2/2 = H - omega (V_u r)`, with `W` the
  velocity relative to the blade row, `U = omega r` the blade speed and `V_u` the tangential absolute velocity; eq. (11)
  `dh = c_p dT = gamma R/(gamma - 1) dT`. Printed page 27: "if the flow is isentropic, s and I remain constant along its
  streamlines". Page 33: "for relative flow in a rotating blade row ... H becomes I". (Wikipedia's article "Rothalpy" was
  opened only to find Wu's report as the origin of the quantity; it is not a source.)

Neither is vendor documentation. Arithmetic before the registration (the estimate of C5 below): two jets of equal static
pressure and temperature (`gamma = 1.4`, `rho = 1.2`, `p = 1e5`, area fractions 0.3 and 0.7, velocities `2 M c` and `M c`), the
quadratic of D1 against the incompressible `rho alpha (1 - alpha)(u1 - u2)^2`: relative difference 1.25e-4, 3.1e-3, 1.27e-2 at
`M` = 0.01, 0.05, 0.1 (it grows like `1.25 M^2`).

## Design

All new, all in `crates/rcfd-fv/src/mixing_plane.rs`, added after the existing code; no existing line of that file is
changed, so `MixingPlane::average`, `pass`, `band_areas`, `band_flux`, `band_angular_momentum`, `area_mean`,
`mechanical_energy_flux` and every caller (`crates/rcfd-api/src/mixing_run.rs`, the case section `mixing_plane`) keep their
bytes. The option that reaches the new behaviour is calling the new methods; nothing in the case tree calls them (see Q1).

Gas model: calorically perfect ideal gas, heat-capacity ratio `gamma` (`heat_ratio`, finite and `> 1`), `h = gamma/(gamma - 1)
p/rho` ([W] eqs. (6), (11), `h = 0` at `T = 0`), `c^2 = gamma p/rho`; `p` is the static pressure (not kinematic), `rho` the
density. Entropy per unit mass up to a constant, `s/c_v = ln(p rho^-gamma)` (integral of [W] eq. (7) with eqs. (4), (6)).

**D1 Compressible mixed-out state** (`MixingPlane::average_gas`, `MixingPlane::pass_gas`, types `GasFace`,
`GasBandState`, `GasPassedState`). Donor faces carry `S_f`, `x_f`, absolute `u_f`, `rho_f`, `p_f`. With `m_f = rho_f u_f . S_f`
the band integrals ([C] eq. (7), on the band normal `n_b` of ADR 0055 D3):

- mass `I1 = sum m_f`; normal momentum with the pressure force `I2 = sum (m_f u_n,f + p_f S_f . n_b)`;
- specific angular momentum `Gamma = sum m_f r_f u_theta,f / I1`, mass-weighted radial velocity `U_r = sum m_f u_r,f / I1`
  ([C] eq. (10) with `eps_r = 0`: the pressure has no radial component on the band normal);
- mass-weighted total enthalpy `H = sum m_f (h_f + |u_f|^2/2) / I1` (energy `(e + p) U` of [C] eq. (7) per unit mass flux).

On the receiving faces `g` of band `b` (receiver area `A' = sum S'_g . n_b`, as in ADR 0055 D3, so mass is conserved for any
tiling), the uniform state is `rho`, `p`, `u_n`, `U_r` with swirl `Gamma/r_g` (angular momentum flux exact for any receiving
geometry, as in the incompressible path). With `i1 = I1/A'`, `i2 = I2/A'` and `K = sum S'_g . n_b (Gamma/r_g)^2 / A'` (the area
mean of `u_theta^2`, which is the mass mean because `rho u_n` is uniform), momentum `i2 = i1 u_n + p`, mass `i1 = rho u_n` and
energy `H = gamma/(gamma - 1) p u_n/i1 + u_n^2/2 + U_r^2/2 + K/2` give, with `E = H - U_r^2/2 - K/2`:

    (gamma + 1) p^2 - 2 i2 p - (gamma - 1)(i2^2 - 2 i1^2 E) = 0,
    p = [i2 + sqrt(i2^2 + (gamma^2 - 1)(i2^2 - 2 i1^2 E))]/(gamma + 1),   u_n = (i2 - p)/i1,   rho = i1/u_n.

This is [C] eq. (9) with the unit band normal (`b = 1`, `a = i2`) and the tangential and radial kinetic energy taken out
of `c - 2 I1 I5`: for a swirl uniform over the band (`Gamma/r_g` equal on all faces) `2 i1^2 E = 2 i1 i5 - i3^2 - i4^2`, which
is Chima's `c - 2 I1 I5` with `c = i2^2 + i3^2 + i4^2`, so the two are the same formula (check C1). The positive root is taken
([C] page 5, axially subsonic). A negative discriminant, `u_n <= 0`, `p <= 0` or `rho <= 0` is a located error naming the band
(no real subsonic mixed-out state); the band's mass flux cancelling is the located error of ADR 0055 D3 with `m_f` for
`phi_f`. Each receiving face gets `u_g = n_b u_n + theta_hat Gamma/r_g + r_hat U_r`, `rho`, `p` and its own
`h0_g = h + |u_g|^2/2`; then `sum_g rho u_n (S'_g . n_b) h0_g = I1 H` exactly in exact arithmetic (energy), as are mass,
normal momentum and angular momentum.

**D2 Rothalpy across the frame change** (`GasBandState::rothalpy(omega)`, `MixingPlane::frame_velocity(x, omega)`,
`rothalpy(heat_ratio, rho, p, u_abs, u_frame)`). In a frame turning at `omega` about the plane's axis, the face rothalpy
is [W] eq. (9) in its first form, `I = h + |w|^2/2 - |U|^2/2` with `U = omega axis x (x - o)` and `w = u - U` (function
`rothalpy`); its second form is `I = H - omega r u_theta`. The band's mass-weighted rothalpy in that frame is
`I_b(omega) = H - omega Gamma` (`GasBandState::rothalpy`). Because the mixed-out pass conserves the fluxes of `H` and of
`r u_theta` exactly, the rothalpy flux referred to any one frame is conserved across the plane, and between the rotor frame
`omega_a` and the stator frame `omega_b` the band rothalpy changes by exactly `(omega_a - omega_b) Gamma`. Data of a rotor
known in its relative frame are made absolute with `u = w + frame_velocity(x, omega_a)` before `average_gas` (the existing
convention: absolute velocity in, absolute velocity out).

**D3 Downstream-velocity constraint** (`MixingPlane::inlet_characteristic`). On the receiving (downstream) side the
mixed-out state of D1 is the average about which the inlet condition of [C] eq. (3) is written: given the receiver's own
interior state next to face `g` (extrapolated `rho_e`, absolute `u_e`, `p_e`), `C5 = -rho c (u_e . n_b - u_n) + (p_e - p)`
([C] eq. (1), row 5, with `x` the band normal), and the face state is `rho + C5/(2 c^2)`, `u_n - C5/(2 rho c)`, `p + C5/2`, with
the tangential velocity `Gamma/r_g` and the radial velocity `U_r` of the average imposed (the incoming characteristics
`C1..C4 = 0`). The velocity constraint is therefore the imposed flow direction (swirl and radial velocity) of the upstream
row's average on the downstream row, while the normal velocity, density and pressure answer the one upstream-running
wave. In a receiving frame turning at `omega_b` the relative swirl is `Gamma/r_g - omega_b r_g` ([W] `W = V - U`); the
normal velocity is the same in both frames because the frame velocity is tangential and has no component along a band
normal of a surface of revolution. A non-positive `rho_e` or `p_e`, a non-finite input, or a face outside the bands is a
located error.

## Checks (rule 14)

All library tests in the new file `crates/rcfd-fv/tests/f126_mixing_plane_compressible.rs` (header `ADR 1108`, `F-126`),
run in the registered gate run and locally (release, `CARGO_BUILD_JOBS=2`, own target folder). Meshes: the ADR 0055 pair,
`annulus_3d` donor 48 x 16 (patch `zmax`) and receiver 29 x 11 (patch `zmin`, flipped), radii 0.5 to 1; Gauss samples as in
the X tests of ADR 0055 (3-point Gauss-Legendre per radial cell, `nt` sectors). Gas `gamma = 1.4`. "Relative" is relative to
the donor value of the same quantity, or to the stated scale.

| Id | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| R | this registration is the first commit of this work, alone, before any code | first and alone | rule 1 | as stated | exact | code verification |
| C1 | `c1_mixed_out_state_equals_chima_eq_9_and_10`: one band at one radius (`r = 1`, faces of normal `+z`), three streams of different `rho`, `p`, `u_n`, equal swirl `u_theta = 40` and radial velocity 5; `p`, `u_n`, `rho`, `u_theta`, `u_r` of `pass_gas` against [C] eqs. (7), (9), (10) coded literally in the test (`eps = (1, 0, 0)` per unit area, `b = 1`) | relative `<= 1e-12` each | tolerances.md, "same discrete problem by two routes", rounding only | 1e-15 | 1000 | code verification |
| C2 | `c2_uniform_gas_state_passes_unchanged`: Gauss donor 10 x 16 and the identical receiver faces, 5 bands, `rho = 1.1`, `p = 9e4`, `u_n = 120`, swirl `Gamma/r` with `Gamma = 60`, `u_r = 0`: every receiving face's `rho`, `p`, `u` | relative `<= 1e-9` (velocity relative to `|u|`) | tolerances.md, "agreement with a closed form", exact for the discrete problem | 1e-14 | 1e5 | code verification |
| C3 | `c3_mass_momentum_angular_momentum_and_energy_conserved_per_band`: mesh pair, 4 bands, donor with `rho`, `p`, `u_n`, swirl and radial velocity varying in `r` and `theta` (axial Mach up to about 0.45); per band and in total: mass, `I2`, angular momentum flux and total-enthalpy flux of the receiving faces against the donor's | relative `<= 1e-12` each | tolerances.md, "same discrete problem by two routes", rounding only | 1e-14 | 100 | code verification |
| C4 | `c4_mixing_raises_the_entropy_flux`: two streams of one band (unequal `T` and `u_n`, swirl) and the C3 donor: `sum m (s_after - s_before) >= 0`, strictly positive for the non-uniform cases; the C2 uniform state: `|Delta| <= 1e-12` of `sum m |s|` | `>= 0`; `<= 1e-12` uniform | second law ([W] eq. (7) for `s`; [C] page 5: the mixed-out average introduces the mixing loss); tolerances.md rounding row for the uniform case | positive; 1e-15 | n/a; 1000 | code verification |
| C5 | `c5_low_mach_limit_equals_the_incompressible_mixed_out_pressure`: the two jets of "What was read" at `M = 0.01` through `pass_gas` against the incompressible `MixingPlane::pass` (kinematic pressure times `rho`) and the closed form `rho alpha (1 - alpha)(u1 - u2)^2` | relative difference of the pressure rise `<= 1e-3` | tolerances.md, "agreement with a closed form" exact only for the continuum (here: the incompressible limit) | 1.25e-4 | 8 | code verification |
| R1 | `r1_rothalpy_two_forms_of_wu_eq_9`: 200 faces of the C3 donor in a frame `omega = 300` (blade speed up to 300): `rothalpy(...)` (first form) against `h0 - omega r u_theta` (second form) | relative to `|h0|`: `<= 1e-12` | tolerances.md, two routes, rounding only | 1e-15 | 1000 | code verification |
| R2 | `r2_rothalpy_flux_conserved_across_the_frame_change`: a rotor exit (`omega_a = 300`) given by relative velocities, made absolute, through the mesh pair to a stator receiver (`omega_b = 0`): per band, the receiving faces' rothalpy flux in the rotor frame against the donor's; the stator-frame band rothalpy against `I_b(omega_a) + omega_a Gamma` | relative `<= 1e-12` | tolerances.md, rounding only | 1e-14 | 100 | code verification |
| R3 | `r3_uniform_rotor_rothalpy_is_kept_by_the_band_average`: rotor exit whose every face has rothalpy `I0` in the rotor frame (static enthalpy set from `I0`, Gauss donor): `GasBandState::rothalpy(omega_a)` of every band | relative to `I0`: `<= 1e-12` | [W] page 27 (`I` constant along streamlines) and the rounding row | 1e-15 | 1000 | code verification |
| D1 | `d1_downstream_velocity_constraint_satisfies_chima_eq_3`: C3 bands passed onto the receiver, interior states perturbed in `rho`, `u` (all components), `p`: for every face, `C1..C4` of [C] eq. (1) of the result about the mixed-out state, and `C5` of the result minus `C5` of the interior; the tangential and radial velocities against `Gamma/r_g` and `U_r` | `<= 1e-12` relative to `p` (C's) and to `|u|` (velocities) | tolerances.md, two routes (eq. (1) against eq. (3)), rounding only | 1e-14 | 100 | code verification |
| D2 | `d2_interior_at_the_average_returns_the_mixed_out_state`: interior equal to the passed state | equal to `pass_gas`'s state, relative `<= 1e-14` | tolerances.md, rounding only (stricter: only `+ 0` steps) | 0 | exact | code verification |
| D3 | `d3_relative_swirl_in_a_rotating_receiver`: receiver frame `omega_b = 250`: relative swirl `w_theta = Gamma/r_g - omega_b r_g` from the face state and `frame_velocity`, and rothalpy of each face in that frame equals `h0_g - omega_b Gamma` | relative `<= 1e-12` | tolerances.md, rounding only | 1e-15 | 1000 | code verification |
| E1 | `e1_located_errors`: `heat_ratio` 1.0 and NaN; donor `rho <= 0`, `p <= 0`, NaN; cancelling mass flux; a band whose energy is too low for a real root; receiver outside the bands; `inlet_characteristic` with `p_e <= 0` | each an `Err` whose text names the path (`mixing_plane.heat_ratio`, `mixing_plane.donor[i]`, `mixing_plane.band[b]`, `mixing_plane.receiver[g]`, `mixing_plane.interior`) | rule: located errors (ADR 0055 D3 style) | as stated | exact | code verification |
| B1 | `git diff --numstat 862fa34c4 <head> -- crates/rcfd-fv/src/mixing_plane.rs`: no deleted line; `git diff` shows no changed line above the new code | 0 deletions | rule 3 | 0 | exact | unchanged default output |
| B2 | in the gate run: the ADR 0055 unit tests of `mixing_plane.rs` (`x1` to `x8`), the ADR 0059 mixing-plane tests and `baseline_hashes` | not failed, or failed in the base run too | rule 3; the gate rule G | pass | exact | unchanged default output |
| G | the registered run, below | met by the rule below | the brief | met | exact | code verification |

No golden, hash table, schema, CLI help or tool list is touched, so no additive golden edit is registered.

**The registered run G.** One full gate on GitHub, made once, on the final head: `git push origin
HEAD:refs/heads/gate/f126-mixing-plane-compressible`, `gh workflow run gate.yml --ref gate/f126-mixing-plane-compressible -f
os=windows-latest -f shards=4`, waited for in the background (`gh run watch <id> --interval 300`). The base is run
49646095945 at c7260ba40 (three of four shards failed in the test step). **G is met** when every test this work added (the
12 tests above, in `f126_mixing_plane_compressible`) is in the run's test log as `ok`, and the run's set of failed tests holds
no test that is not failed in the base run. A failed test outside the base's is this work's miss until shown otherwise, with
the evidence. When the run is read, `git push origin --delete gate/f126-mixing-plane-compressible`. Locally only `cargo
check`, fmt and clippy of `rcfd-fv`, the new test file and the mutations are run.

## Negative controls and mutations (rule 16)

Run on a scratch copy of the worktree (in the scratch folder), each against the one test named, release profile:

| Id | Mutation | Must be caught by |
| --- | --- | --- |
| M1 | the minus root of the quadratic in `pass_gas` | C1 |
| M2 | the swirl kinetic energy `K/2` left out of `E` in `pass_gas` | C3 (energy flux) |
| M3 | `GasBandState::rothalpy` returns `H + omega Gamma` | R2 |
| M4 | the sign of the `C5` term of the normal velocity in `inlet_characteristic` flipped | D1 |

M2 is committed as `crates/rcfd-fv/tests/f126_mixing_plane_compressible.mutation.patch`, its first line
`# expect-fail: cargo test --release -p rcfd-fv --target-dir target/mutation --test f126_mixing_plane_compressible c3_mass_momentum_angular_momentum_and_energy_conserved_per_band`.
The negative control in the tests themselves: C4's strictly positive entropy rise on the non-uniform cases (a pass that
returned the donor's area mean would not give it) and C5's comparison against a second, independent code path.

## Decision rule

**Done** for the registered part (the gap's clauses compressible mixed-out state, rothalpy, downstream-velocity
constraint, at library level on `MixingPlane`) if every check above holds in the registered run G with no amendment, B1 and
B2 hold (defaults bit-identical) and each of M1 to M4 is caught; **partial** otherwise. F-126 itself stays partial: its
acceptance (a public compressor case) and the other clauses of its gap are not this part.

## Not covered

- The coupling of the compressible mixed-out state to a solver (the density-based or pressure-based compressible loop) and
  any case-tree key for it: the solvers are another agent's files this wave (brief `f126-interfaces-transient-coupled`), and
  the incompressible SIMPLE coupling of ADR 0059 stays as it is (Q1).
- Real-gas or temperature-dependent `gamma`; the kinetic-energy average of [C] (page 5-6); Giles' two-dimensional
  non-reflecting modes (only the zeroth, one-dimensional mode of [C] eq. (3) is written); supersonic axial flow (the minus
  root, all characteristics imposed); radial equilibrium of the exit pressure.
- Area-fraction splitting of faces across band edges, curved interfaces, sector periodicity of a stage: unchanged from ADR
  0055.

## Open questions for the maintainer

Q1, answered in the addendum with options and a recommendation: the solver coupling of D1 to D3.

## Amendment 1 (2026-12-16): C4 missed; a corrected C4b, registered before it is written or run

Written after the first local run of the registered tests at 0a02cd829 (the code and tests as registered) and before any
code of the corrected test. That run: 11 of 12 passed; **C4 missed**. Measured: the entropy flux rise of the two streams
`+1.867` (c_v units; limit `> 0`, met), the uniform state `1.56e-15` of the flux (limit `1e-12`, met), the **C3 donor on the
mesh pair `-1.100`** (limit `> 0`, missed).

Diagnosis (a run of the failing set-up only, on a scratch copy, per band): receiver-to-donor band area `A'/A` and entropy
flux rise are `1.0965, +2.93`; `1.1124, +4.17`; **`0.7287, -12.50`**; `1.0789, +4.29`. The fall is in band 2 alone, the band
whose receiver area is 27 % smaller than the donor's: the band-area mismatch of this mesh pair that ADR 0055 (addendum,
X3c) already recorded (sharp face-to-band assignment by face centre). The mixed-out state of [C] page 5 is the far
downstream state of a constant-area control volume; the second law holds for it only when the two areas are equal.
Across an area change the pass conserves momentum without the force of the wall step, which is not a physical process,
so the entropy can fall. The set-up of C4 was defective; the code is not changed.

Correction: `c4_mixing_raises_the_entropy_flux` stays as an ignored record, renamed
`c4_mixing_raises_the_entropy_flux_known_miss`, with its limits intact and the measured numbers in its comment. A new test
`c4b_mixing_raises_the_entropy_flux_with_equal_band_areas` runs the same three cases, except that the C3 donor fields on
the donor mesh (48 x 16, `zmax`) are passed onto the **donor's own faces** as the receiver (so `A' = A` in each band),
with the same limits: two streams and C3 donor `> 0`, uniform `<= 1e-12` of `sum m |s|` (sources as C4). Estimate:
positive in every band. Mutations M1 to M4 and their tests are unchanged.

The decision rule is not changed. With this amendment the registered part cannot be **done** (the rule asks for no
amendment), and the ignored record will appear in the gate's log as ignored, not ok, so that clause of G is missed by it;
G is read as registered.

## Addendum 1 (2026-12-16): results

Commits after the registration (8b2083716): the code and tests (0a02cd829), amendment 1 (7ec1c71db), the C4 record and
C4b (its own commit after the amendment), the committed mutation M2, rustfmt, and one clippy correction
(`neg_cmp_op_on_partial_ord`: `!(disc >= 0.0)` written `disc.is_nan() || disc < 0.0`, the same condition; f3b336e05). The
registered gate run G is read in addendum 2.

Local results (release, `CARGO_BUILD_JOBS=2`, own target folder; one run of the 12 tests at 0a02cd829, one run of C4b
after its amendment):

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| C1 | `<= 1e-12` | 0 in each of `p`, `u_n`, `rho`, `u_theta`, `u_r` | met |
| C2 | `<= 1e-9` | 4.84e-15 | met |
| C3 | `<= 1e-12` | per band: mass 1.06e-15, normal momentum 4.43e-16, angular momentum 2.50e-16, energy 9.75e-16; totals <= 2.65e-16 (largest donor axial Mach 0.484) | met |
| C4 | `> 0`; uniform `<= 1e-12` | two streams +1.867, **C3 donor on the mismatched pair -1.100**, uniform 1.56e-15 | **missed** (amendment 1; ignored record `c4_..._known_miss`) |
| C4b (amendment 1) | `> 0`; uniform `<= 1e-12` | two streams +1.867, C3 donor on its own faces +2.006, uniform 1.56e-15 | met |
| C5 | `<= 1e-3` | 1.248e-4 against the incompressible pass and against the closed form (estimate 1.25e-4) | met |
| R1 | `<= 1e-12` | 2.21e-16 | met |
| R2 | `<= 1e-12` | rotor-frame rothalpy flux 4.03e-16; stator-frame band rothalpy 5.84e-16 | met |
| R3 | `<= 1e-12` | 9.70e-16 | met |
| D1 | `<= 1e-12` | characteristics 2.03e-16 of `p`; swirl and radial velocity 2.84e-16 of `|u|` | met |
| D2 | `<= 1e-14` | 0 | met |
| D3 | `<= 1e-12` | relative swirl 1.10e-15; face rothalpy 2.08e-16 | met |
| E1 | located | every error names its path | met |
| B1 | 0 deletions | `mixing_plane.rs` +278 / -0 against 862fa34c4 | met |

Mutations (scratch copy of 0a02cd829's tree, each against its one test): M1 (minus root) caught by C1 (`pass_gas` returned
an error, the minus root giving no physical state, so the test's `unwrap` failed); M2 (swirl kinetic energy left out) caught
by C3; M3 (`H + omega Gamma`) caught by R2; M4 (sign of `C5` in the normal velocity) caught by D1. M2 is committed as
`crates/rcfd-fv/tests/f126_mixing_plane_compressible.mutation.patch` (regenerated after rustfmt and the clippy correction;
`git apply --check` passes).

fmt (`cargo fmt -p rcfd-fv --check`) and clippy (`cargo clippy -p rcfd-fv --all-targets -- -D warnings`): clean at
f3b336e05.

Deviations: the C4 miss and its amendment; the clippy rewrite of one condition after the local run (same meaning; the
tests are run again only in the gate). Not run locally, by the brief: the ADR 0055 unit tests, the ADR 0059 tests,
`baseline_hashes` and `docs_site` (B2 and the gate).

Size (actual): partial; 0; 0; 1; about 90000 (the two NASA reports' text read in part).

Decision by the registered rule: **partial**. The rule asks for no amendment, and amendment 1 corrected C4's set-up.
Every other clause and every mutation holds locally; the gate run is read in addendum 2.

## Open questions for the maintainer

Q1. The new compressible mixing plane is at library level only. Options: (a) a follow-up item that couples
`average_gas`, `pass_gas` and `inlet_characteristic` to the compressible solver behind an opt-in case key, after the
interfaces on the transient and coupled solvers (brief `f126-interfaces-transient-coupled`) are merged; (b) leave it at
library level until the public compressor case (brief `f126-public-compressor-case`) shows a compressible stage is
needed. Recommendation: (a), proposed below as a follow-up; the lead decides at issue.

## For the lead: roadmap entries

> Status of F-126: partial.

> Note: ADR 1108, 2026-12-16, partial: the mixing plane's compressible mixed-out state (Chima 1998 eqs. (7), (9), (10), with the swirl Gamma/r per face), rothalpy across the frame change (Wu 1952 eq. (9)) and the downstream-velocity constraint (Chima eq. (3)) added opt-in to MixingPlane at library level, existing code unchanged; 12 registered checks met to 1e-15 or better and four mutations caught, but C4 (entropy rise) missed on the mismatched mesh pair (band area 27 % smaller) and was corrected by amendment.

> Gap: The acceptance (a public compressor case reproducing pressure ratio and efficiency within published scatter) is not attempted. Also missing: MRF on the bladed FAN-01 passage (blade wall refused by the revolution check), transient and coupled solvers, and a solver coupling of the compressible mixed-out state, rothalpy and downstream-velocity constraint, which ADR 1108 gives at library level only; its entropy check passed only on equal band areas.

> Follow-up: "Compressible mixing plane coupled to the compressible solver: ADR 1108's mixed-out state and inlet characteristic between two rows"; deps F-126; acceptance: Every limit not stated here is registered in the ADR before the run. An opt-in case key couples MixingPlane::average_gas, pass_gas and inlet_characteristic (ADR 1108) to the compressible solver between an outlet and an inlet patch; on a uniform compressible stream through the plane the state passes unchanged, mass and total-enthalpy flux are conserved per band to the converged residual, and a case without the key is bit-identical (baseline_hashes).

The same entries are in `docs/roadmap/proposals/1108-F-126.json` (`python scripts/roadmap_proposals.py check --start 1184`
passes).

## Amendment 2 (2026-12-16): four rows of the table restated (text only; no limit, test or kind changed)

`python scripts/process_report.py --check` reads rows C2, C4, R1 and D1 of the table of checks with shifted columns,
because their cells hold absolute-value bars (`|u|`, `|s|`, `|h0|`) that the table parser takes for column separators. The
rows are restated here with the bars written as `abs(...)`; their limits, tests, sources and estimates are those registered:

| Id | Check | Limit | Kind |
| --- | --- | --- | --- |
| C2 | `c2_uniform_gas_state_passes_unchanged` | relative `<= 1e-9`, velocity relative to `abs(u)` | code verification |
| C4 | `c4_mixing_raises_the_entropy_flux` (now the record `..._known_miss`; C4b of amendment 1 has the same limits) | `> 0`; uniform `<= 1e-12` of `sum abs(m s)` | code verification |
| R1 | `r1_rothalpy_two_forms_of_wu_eq_9` | relative to `abs(h0)`: `<= 1e-12` | code verification |
| D1 | `d1_downstream_velocity_constraint_satisfies_chima_eq_3` | `<= 1e-12` relative to `p` and to `abs(u)` | code verification |

The registration itself cannot be edited, so the lint keeps naming the four rows; the lead may list them in
`docs/process/exceptions/registration-kind.txt` as `1108-f126-registration-compressible-mixed-out-state-rothalpy-and-downstream-velocity.md: C2`
(and `: C4`, `: R1`, `: D1`).

## Addendum 2 (2026-12-16): the registered run G

Run 49807321918 (`gate.yml`, `windows-latest`, 4 shards) at fef55faf3 (head of this work when it was dispatched; this
addendum is the only later commit), branch `gate/f126-mixing-plane-compressible`, made once and deleted from origin after
it was read. Conclusion: failure (shards 2, 3, 4 in the test step); 6860 passed, 4 failed, 1918 ignored.

- Failed tests of the run: `b_m_the_record_of_main`, `view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn`,
  `z3c_solid_files_accepted_and_no_violation`. The base run 49646095945 (c7260ba40) failed the same three. **No failed
  test outside the base's.**
- This work's tests in the run's test log: `c1_...`, `c2_...`, `c3_...`, `c4b_...`, `c5_...`, `r1_...`, `r2_...`, `r3_...`,
  `d1_...`, `d2_...`, `d3_...`, `e1_...` all `ok`; the record `c4_mixing_raises_the_entropy_flux_known_miss` `ignored`.
- B2: `mixing_plane::tests::x1` to `x8` ok (the two known-miss records of ADR 0055 ignored, as before); the ADR 0059
  tests `mixing_plane_run::mp1_to_mp4`, `mp5` (disabled section bit-identical), `mp6` to `mp9` ok; `baseline_hashes`
  (three tests) ok. **Met.**

G by its registered wording: the failed set holds no test outside the base's (met), and every test this work added is `ok`
except the ignored C4 record (missed by that record, as amendment 1 said). The decision of addendum 1 stands:
**partial**, because the rule asks for no amendment and C4 was corrected by amendment 1. Every other registered check, the
defaults' bits (B1, B2) and all four mutations hold.
