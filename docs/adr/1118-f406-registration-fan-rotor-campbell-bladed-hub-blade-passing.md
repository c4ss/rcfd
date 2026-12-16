# ADR 1118: F-406 registration: the fan rotor demonstration (Campbell table of the blade, the bladed hub by cyclic symmetry, response to blade-passing forcing)

Status: **REGISTERED 2026-12-16, written before any code of F-406 and before any run of its checks.** Before this text no
library or test code of this registration was written and nothing was compiled or run: the files under "What was read" were
read and the arithmetic below was done by a script in the scratch folder (plain Python, no library of the repository).
Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f406-fan-rotor-campbell.md` ([the brief](briefs/f406-fan-rotor-campbell.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f406-fan-rotor-campbell`, at the
brief's commit ed79c1f70. Scratch folder `E:/projects/cfd/w49i-work/f406-fan-rotor-campbell-scratch`. It is the registration
of the stub [ADR 0309](0309-rotating-fan-blade-campbell-cyclic-and-blade-pass-response.md) (plan
[ADR 0290](0290-structural-solver-intermediate-tier-plan.md)).

## The item

The acceptance of F-406 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. Blade of the parametric fan geometry in quadratic tetrahedra, clamped at the hub, at registered speeds from rest to the registered maximum: the Campbell table of the four lowest modes is written from a solid case file, with every crossing of the engine orders 1 to the blade count listed; at rest the frequencies have the bits of F-387; for each mode the slope of omega^2 against Omega^2 at the lowest speed equals the Rayleigh quotient phi^T (K_sigma,1 - M_perp) phi of the mode at rest within 1 percent and lies between -1 and the registered flap bound; between two meshes (the second with at least twice the elements) the first frequency at the maximum speed changes by less than 5 percent, both recorded. Bladed hub with Z blades: the sector frequencies for harmonic indices 0 to Z/2 equal those of the full rotor on the coarse mesh within 1e-6 (heavy record). Blade-passing response: at a registered Campbell crossing the tip amplitude under a unit pressure harmonic equals the modal estimate (participation over 2 zeta omega^2) within 1 percent and falls to the static value within 1 percent at one tenth of the frequency. The page docs/structural-solver.md states the scope, that the Coriolis term is neglected, that the damping is assumed and that nothing is validated against a measured blade.

The brief gives this registration the whole item. It is a demonstration: new test files, a section of the user page, no
solver change. The prerequisites F-394, F-399, F-403 and F-387 are done; F-396 is partial (its flap-lag identity on a beam
misses, Coriolis neglected). No clause of F-406 uses the flap-lag identity, and the acceptance itself neglects Coriolis, so
no clause is registered as waiting on F-396.

## What was read

AGENTS.md; the rules (version 6); the brief; the roadmap entries of F-406, F-387, F-394, F-396, F-399 and F-403 (by a
script); ADR 0309 in full; `crates/rcfd-fem/tests/sb_fan_blade.rs` in full (the blade of F-387, its options: four modes,
tolerance `1e-12`, backward residual); `crates/rcfd-api/tests/solid_case_fan_blade_f593.rs` lines 1 to 390 (the blade as a
case-file mesh source, `generator = "fan_blade"`, FB3: the file's modes equal the library's
`computer_fan_blade_tet10(default, 0, [12, 2, 8])` to the bit); ADR 0852's checks and Addendum 1 (FB3: 188.832747,
591.274531, 1283.053578, 1834.966925 Hz on M1); ADR 0500 lines 58 to 140 and 320 to 345 (M2 modes 186.05, 581.45, 1240.72,
1750.24 Hz, mode 1 the first flap-bending mode, mode 2 the torsion and edgewise family);
`crates/rcfd-api/src/solid_case.rs` lines 2384 to 2905 (`intermediate_schema`, `[rotating]`, its refusals, `run_intermediate`,
the report's `campbell` with its `crossings`, the CSV); `crates/rcfd-fem/src/rotating.rs` lines 320 to 925
(`RotatingPart::new`, `operator`, `slope`, `modes` with the exact `modal_analysis` at speed 0, `campbell`, `mac`,
`engine_order_crossings`, `CampbellTable::crossings`, `to_csv`, `to_json`); `crates/rcfd-fem/src/harmonic.rs` lines 1 to 60,
283 to 312, 405 to 615 (the mode superposition, `ModalDamping::Ratio`, the static correction and its `prestress`, which adds
`K_sigma` but not the spin-softening mass); `crates/rcfd-fem/src/harmonic_direct.rs` lines 1 to 40 (the direct solve takes
`K_sigma`, not `M_perp`); `crates/rcfd-fem/src/cyclic.rs` lines 1 to 75, 784 to 900, 1200 to 1240 (`modal_analysis_harmonic`,
`HarmonicModes`, `full_rotor`: the mesh and sets copied, not the constraints); `crates/rcfd-fem/src/mpc.rs` lines 1035 to 1140
(`harmonic_transformation`: a `Constraint::Linear` acts on both parts); `crates/rcfd-fem/src/tie.rs` lines 1 to 95 and 740 to
830 (`add_tie`, `TieOptions`, `assemble_parts`, `TieMethod::NodeToSurface`); `crates/rcfd-fem/src/builders.rs` lines 80 to 156
(`hex_box` and its sets `xmin` .. `zmax`, node and surface); `crates/rcfd-mesh/src/fan_design.rs` lines 200 to 260
(`ComputerFan::default()`: 7 blades, `r_hub` 0.0215 m, `r_tip` 0.058 m, motor hub from z = 0.001 m, length 0.024 m, 4 struts);
`.github/workflows/gate.yml` (every non-ignored test in release, one process per test, four shards);
[docs/process/tolerances.md](../process/tolerances.md).

Sources of the reference values (rule 4): none outside the repository. The flap bound and the estimate of BP2 are derived
here from the Euler-Bernoulli cantilever (first principles), and the check of that derivation is that it reproduces ADR 0403's
recomputed Rayleigh quotient 1.1933 of the radial beam without hub offset. They go in
`docs/reference-data.d/1118-F-406.part`.

## Arithmetic before this registration (scratch script `southwell.py`, output `southwell.out`)

1. **The blade.** `ComputerFan::default()`, blade 0: span `L = 0.0365 m`, hub ratio `e = r_hub / L = 0.589041`, `Z = 7`
   blades, so harmonic indices 0 to 3 (`Z / 2` rounded down) and engine orders 1 to 7. Mesh M1 = `[12, 2, 8]` (1056 Tet10,
   F-387's coarse mesh), M2 = `[24, 2, 16]` (4416 Tet10, 4.18 times M1).
2. **The flap bound.** A radial beam clamped at `r_h`, tip `R = r_h + L`, uniform, spinning at `Omega`: the centrifugal
   tension `T(r) = rho A Omega^2 (R^2 - r^2) / 2`, and the first-order slope of a flap mode `w_n` (no spin softening, the
   motion parallel to the axis) is the Southwell coefficient `K_n(e) = int_0^1 ((1 + e)^2 - (e + x)^2)/2 w_n'(x)^2 dx /
   int_0^1 w_n^2 dx` (x = (r - r_h)/L, `w_n` the clamped-free mode, `1 + cos(beta) cosh(beta) = 0`). Simpson with 4000
   intervals: `K_1(0) = 1.19334` (ADR 0403: 1.1933, the same quantity), and at `e = 0.589041`: `K_1 = 2.11865`,
   `K_2 = 11.57175`, `K_3 = 32.55734`, `K_4 = 66.36692`. The registered flap bound of mode `n` of the blade (n = 1 to 4, in
   increasing frequency at rest) is `K_n(e)`: the slope of the pure flap mode of that order, the largest stiffening of a
   mode of that order on a uniform blade. It is not a proven bound for a tapered, twisted solid; it is the registered
   plausibility bound the acceptance asks for.
3. **Estimates of the slopes.** Mode 1 is the flap-bending mode (ADR 0500); its motion is normal to staggered sections (40
   to 62 degrees), so about 0.6 of its kinetic energy is perpendicular to the axis: slope about `2.1 - 0.6 = 1.5` (margin to
   `K_1` 1.4). Mode 2 (torsion and edgewise): about `K_1 - 1 = 1.1` (margin about 10). Modes 3, 4: below `K_2`, `K_3`.
   Lower bound: `phi^T M_perp phi <= phi^T M phi` (the projector `I - a a^T`), so the slope is at least `-1` while the
   tension quotient is not negative; estimate about `+1`.
4. **The speeds.** 0 to 4000 rpm in steps of 250 rpm (17 speeds, `Omega_j = 250 j 2 pi / 60` rad/s, the largest 418.879
   rad/s). With `f_1 = 188.83 Hz` and slope 1.5 the crossing of mode 1 with order `k` is at `omega_0 / sqrt(k^2 - S)`:
   order 4 at about 311 rad/s (2970 rpm), orders 5, 6, 7 at about 245, 203, 172 rad/s; order 3 at about 433 rad/s (outside).
   Mode 2 (591 Hz) meets order 7 only above 5000 rpm. The registered crossing of BP is that of track 0 with order 4 (the
   strut count of the default frame: the order of the struts' wakes seen by a blade); it exists in the range for any slope
   below `16 - (1186 / 418.9)^2 = 8`.
5. **The slope by a finite difference.** `lambda(Omega) = lambda_0 + S Omega^2 + O(Omega^4)`; the second-order term
   relative to the first is about `Omega_1^2 |G| / delta lambda` with `Omega_1 = 26.18 rad/s`, `|G|` about 2 and the gap to
   the next mode `delta lambda = (2 pi)^2 (591^2 - 189^2) = 1.2e7`: about `1e-4` (margin 100 to 1 percent).
6. **BP: the response at resonance against the single-mode estimate.** At `omega = omega_r` the resonant term is imaginary,
   `phi_r P_r / (i 2 zeta lambda_r)`, and every other term (other modes and the static correction) is real to within
   `2 zeta omega / omega_s`, so `|X|^2 = |resonant|^2 + |rest|^2`. On the uniform cantilever under a uniform load the other
   modes' static share is `-0.0134` of the static tip (below), against the resonant `1.0134 / (2 zeta) = 50.7`: relative
   `2.6e-4`, in quadrature `3.5e-8`. Estimate for the blade `<= 1e-4` (margin 100).
7. **BP: one tenth of the frequency against the static value.** Static tip shares of the clamped-free modes under a uniform
   load: `1.013388, -0.014300, 0.001069, -0.000199, ...` (sum 0.999998). At `omega = omega_1 / 10` mode `r` is amplified by
   `1 / (1 - 0.01 (beta_1 / beta_r)^4)`: `|X| / X_0 - 1 = 1.0233e-2` on the beam. The acceptance's limit is 1 percent: the
   registered estimate is `1.02e-2`, margin 0.98, **a predicted miss** (rule 2: the limit is the acceptance's and is not
   changed; the frequency ratio one tenth is the acceptance's and is not changed). The miss is physical: mode 1 alone is
   amplified by `1/(1 - 0.01) = 1.0101` at one tenth of its frequency.

## Design

No library code changes. One new test file `crates/rcfd-api/tests/si_fan_rotor_f406.rs` (rcfd-api, for the case file; it
uses rcfd-fem and rcfd-mesh as the F-593 test does), its mutation patch, a section of `docs/structural-solver.md`, the
fragment `docs/reference-data.d/1118-F-406.part` and the proposal `docs/roadmap/proposals/1118-F-406.json`.

- **D1. The blade case file.** The text of the test, written to `CARGO_TARGET_TMPDIR/f406/blade_campbell.toml` and run by
  `rcfd_api::solid_case::run_solid_case_any(path, Some(dir))`: `[mesh] generator = "fan_blade"` (default fan, blade 0,
  `divisions = [12, 2, 8]`), the material and clamp of ADR 0500 (E = 2.5e9 Pa, nu = 0.38, rho = 1300 kg/m^3, every component of
  the node set `hub` held), and `[rotating]` with `axis = [0, 0, 1]`, the 17 speeds of arithmetic 4, `modes = 4`,
  `tolerance = 1e-12`, `residual_test = "backward"` (F-387's modal options), `orders = [1, 2, 3, 4, 5, 6, 7]`, the default
  `table = "campbell.csv"`, stress stiffening and spin softening on, Coriolis off. M2 is the same text with
  `divisions = [24, 2, 16]` and `speeds = [418.879...]` (the largest speed alone).
- **D2. The Rayleigh quotient.** A library `RotatingPart::new(model, [0, 0, 1], [0; 3], options)` on
  `computer_fan_blade_tet10(default, 0, [12, 2, 8])` with the same material, clamp and modal options; `part.slope(phi_t)` of
  the track's mode at speed 0 is `phi^T (K_sigma,1 - M_perp) phi / phi^T M phi`. The measured slope is
  `(lambda_t(Omega_1) - lambda_t(0)) / Omega_1^2` from the file's table.
- **D3. The bladed hub.** The sector of `Z = 7`: the hub is a Hex8 ring sector `r` in `[r_hub - 0.003, r_hub]`, `theta` in
  `[theta_c - pi/7, theta_c + pi/7]` (`theta_c` the middle of the angular range of the blade's root nodes), `z` in
  `[0.001, 0.025]` (the motor hub of the default fan), from `hex_box` in `(r, theta, z)` with divisions `[2, 12, 16]`, each node
  mapped to `(r cos theta, r sin theta, z)` (connectivity and sets kept). Parts `hub` and `blade` by `tie::assemble_parts`;
  the material on `hub.all` and `blade.all`; the bore `hub.xmin` held; `Constraint::cyclic("hub.ymin", "hub.ymax", [0, 0, 1],
  [0; 3], 7)`; the blade root tied to the hub's outer surface, `add_tie(model, "blade.hub", "hub.xmax",
  NodeToSurface)`. Sector frequencies: `cyclic::modal_analysis_harmonic(model, &[], k, 3 modes, tolerance 1e-12)` for
  `k = 0..=3`. Full rotor: `cyclic::full_rotor(model)`, its mesh with the same materials, bore and `add_tie("blade.hub",
  "hub.xmax")` over the unions of the copies, `modal_analysis` with `n + 2` modes. The cut-off `f_c` is the smallest third
  sector frequency over `k`; the sector list is every sector frequency below `f_c (1 - 1e-6)` with its multiplicity (1 for
  `k = 0`, 2 for `k = 1, 2, 3`), `n` its length.
- **D4. The blade-passing response.** On the M1 blade at the registered crossing speed `Omega_c` (track 0, order 4, from the
  file's table): `part.modes(Omega_c)` with 4 modes (the rotating modes, M-orthonormal); the load the unit pressure on the
  surface set `pressure` (`nodal_load_vector` of the model with `Load::pressure("pressure", 1.0)`); the damping assumed,
  `zeta = 0.01` for every mode (F-399's value). The response is the mode superposition of `harmonic::HarmonicSolver` (basis
  the four rotating modes, `ModalDamping::Ratio(0.01)`, its own static correction off) plus the static correction of the
  truncated modes on the rotating stiffness, `K_eff^-1 F - sum_r phi_r phi_r^T F / lambda_r` (ADR 0391 D2's formula with
  `K_eff = part.operator(Omega_c)`, reduced by the clamp and factored by `SkylineLdlt`), because the library's correction
  takes `K + K_sigma` but not `- Omega^2 M_perp` (finding of "What was read"). The forcing frequency is the lowest rotating
  mode's own `omega_1(Omega_c)`; the static value is `K_eff^-1 F`. The tip quantity is F-387's: the area mean of the
  displacement over the Tet10 faces of the set `tip` (corner weight 0, mid-edge `A/3`), complex, its amplitude
  `sqrt(sum_k |u_k|^2)`. The modal estimate is `|phi_1,tip| |phi_1^T F| / (2 zeta lambda_1)`.
- **D5. The page.** A section "Fan rotor demonstration (F-406, ADR 1118)" at the end of `docs/structural-solver.md`: the
  scope (the blade's Campbell table, the bladed hub sector, the response at a crossing), that the Coriolis term is neglected,
  that the damping (0.01) is assumed, and that nothing is validated against a measured blade.

## Checks

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| CB1 | D1 from the file: the run is `CaseRun::Intermediate` with a Campbell table of 17 speeds and 4 tracks, every frequency present, no loss of stiffness, the CSV `campbell.csv` written with 18 lines | holds | the acceptance (the table of the four lowest modes written from a solid case file) | holds | 1 | code verification |
| CB2 | every crossing listed: for each order `k = 1..7` the report's `campbell.crossings` of order `k` are exactly those counted by the test from the table (a sign change of `lambda_t - k^2 Omega^2` between two speeds, or a zero), in number and in speed (`<= 1e-12` relative) | equal | the acceptance (every crossing of orders 1 to the blade count listed) | equal; 4 crossings (orders 4 to 7) | 1 | code verification |
| CB3 | at rest: the four frequencies of the table at speed 0 against `modal_analysis` of the library blade with F-387's options, by `f64::to_bits` | 0 differ | the acceptance ("the bits of F-387"); F-387's mesh is `computer_fan_blade_tet10` by ADR 0505 and ADR 0852 FB0, FB3 | 0 | 1 | unchanged default output |
| CB4 | for each track `t = 0..3`: `abs(S_meas - S_RQ) / abs(S_RQ)`, D2 | `<= 1e-2` | the acceptance | `1e-4` | 100 | code verification |
| CB5 | for each track `t`: `-1 <= S_meas <= K_{t+1}(e)` (2.11865, 11.57175, 32.55734, 66.36692; arithmetic 2) | holds, each | the acceptance (between -1 and the registered flap bound); the bound by arithmetic 2 | mode 1 about 1.5 | 1.4 (mode 1) | solution verification |
| CB6 | each listed crossing against a direct solve: `part.modes(Omega_c)`, the mode of largest modal assurance with the track's mode at the speed below, its frequency against `k Omega_c / (2 pi)`, relative | `<= 1e-2` | F-396's acceptance (the crossings on the beam within 1 percent) | `1e-5` | 1000 | code verification |
| CB7 | M2 from the file against M1: the first frequency at 4000 rpm, `abs(f(M2)/f(M1) - 1)`, both recorded; M2 has at least twice M1's elements | `< 5e-2`; `>= 2` | the acceptance | `1.5e-2` (F-387 at rest: 1.47e-2); 4.18 | 3.3 | solution verification |
| HB0 | set-up of D3: the blade's root nodes lie inside the hub sector in `theta` and `z`, and every root node is projected by the tie | holds | D3 (the tie refuses a gap; the sector must hold the root) | holds | 1 | code verification |
| HB1 | sector against full rotor: equal count below the cut-off (the full rotor's `(n+1)`-th frequency at least `f_c (1 - 1e-6)`), and the largest relative difference of the sorted sector list and the full rotor's lowest `n` frequencies | equal; `<= 1e-6` | the acceptance | equal; `1e-10` (ADR 0386: `1.8e-13` on matched boundaries without ties) | 1e4 | code verification |
| BP1 | at the crossing: tip amplitude at `omega_1(Omega_c)` against the modal estimate, relative | `<= 1e-2` | the acceptance | `<= 1e-4` (arithmetic 6) | 100 | code verification |
| BP2 | tip amplitude at `omega_1(Omega_c) / 10` against the static tip amplitude, `abs(ratio - 1)` | `<= 1e-2` | the acceptance | `1.02e-2` (arithmetic 7) | 0.98: predicted miss | code verification |
| DOC1 | `docs/structural-solver.md` has the section of D5 with the words "Coriolis", "neglected", "assumed" and "not validated against a measured blade"; checked by a test reading the page | holds | the acceptance | holds | 1 | code verification |
| D0 | defaults: `git diff ed79c1f70..HEAD` touches no file under `crates/*/src`, no golden, no hash table, no existing test (`baseline_hashes.rs` untouched) | empty | rule 3; tolerance table, "Bit-identity of default output" | empty | 1 | unchanged default output |
| GATE | the one full gate run on GitHub (brief, task 4, dispatched with `-f os=windows-latest -f shards=8`: the lead's message of 2026-12-16 on the maintainer's instruction of that day, "use more shards to speed up the gates", in place of the brief's `shards=4`): every test of `si_fan_rotor_f406` is in its test log as `ok`, and its set of failed tests holds no test that is not failed in the base run 49646095945 (at c7260ba40) | holds | the brief | fails only if BP2 misses (its test then fails) | 1 | code verification |

The tests: `campbell_blade_from_file` (CB1 to CB7, NC1), `bladed_hub_sector_against_full_rotor` (HB0, HB1, NC2),
`blade_passing_resonance` (BP1, NC3), `blade_passing_tenth_frequency` (BP2, alone in its test so that its predicted miss
hides no other row), `doc_page_states_scope` (DOC1). Every row is printed with its number; a test fails at its end if any of
its rows missed. None is ignored: the brief registers long runs against the gate, which runs every non-ignored test; the
estimated time of `bladed_hub_sector_against_full_rotor` in release is a few minutes (a full rotor of about 50 000 unknowns),
the others well under a minute (a deviation from rule 7's two-minute heavy record, by the brief).

### Negative controls

| Id | Control | Limit | Estimate |
|---|---|---|---|
| NC1 | CB4's quotient without the spin-softening mass (a part with `spin_softening(false)`) against `S_meas` of track 0: the relative difference | `>= 5e-2` (CB4 sees the term) | about 0.4 |
| NC2 | the first sector frequency at `k = 0` against that at `k = 1`: the relative difference | `>= 1e-5` (HB1 tells harmonics apart: ten times its limit) | about `1e-3` |
| NC3 | BP1's response with `zeta = 0.02` against the estimate with `zeta = 0.01`: the relative difference | `>= 0.3` (BP1 sees the damping) | 0.5 |

### Planned mutations (each on a scratch copy, run against the one test that should catch it)

| Id | Mutation | Must be caught by |
|---|---|---|
| MU1 (committed, rule 16) | `rotating.rs`, `RotatingPart::slope`: the spin-softening term dropped (`s * quad(kg1)` alone). Patch `crates/rcfd-api/tests/si_fan_rotor_f406.mutation.patch`, first line `# expect-fail: cargo test --release -p rcfd-api --target-dir target/mutation --test si_fan_rotor_f406 campbell_blade_from_file` | CB4 (`campbell_blade_from_file`) |
| MU2 | `rotating.rs`, `RotatingPart::modes`: the exact `modal_analysis` at speed 0 removed (speed 0 takes the operator path) | CB3 (`campbell_blade_from_file`); not caught if the two paths agree in bits |
| MU3 | `rotating.rs`, `engine_order_crossings`: `k2 = order` (not squared) | CB2, CB6 (`campbell_blade_from_file`) |
| MU4 | `harmonic.rs`, `ModalDamping::Ratio`: the term `c_r = zeta omega_r` (the factor 2 dropped) | BP1 (`blade_passing_resonance`) |
| MU5 | `mpc.rs`, `harmonic_transformation`: `theta = 2 pi (k + 1) / N` | HB1 (`bladed_hub_sector_against_full_rotor`) |

## Size

Size (agent): partial; 1; 1; 1; 175000

(Expected partial: BP2 is a predicted miss. One further registration: the follow-up below. One heavy run on the shared
machine: the bladed hub test once. One question for the maintainer.)

## Decision rule

Done for this registration, and for F-406, if every row CB1 to CB7, HB0, HB1, BP1, BP2, DOC1 and D0 holds in the registered
run (the GATE row) with no amendment, NC1 to NC3 hold, and each of MU1 to MU5 is caught (a mutation not caught is a miss of
this rule). Partial otherwise, with the missed rows named. The registered run is the gate run of the brief, made once on the
final head; the local runs are the author's runs of the new test file (brief, task 3), recorded but not the registered run.

## What is not covered

Coriolis coupling (neglected, as the acceptance says; F-415, F-499); the flap-lag identity of F-396; any validation (there
is no measured blade); the strut wakes as a load (the pressure harmonic is a unit uniform pressure on the pressure side, a
pattern, not a computed wake); the bladed hub's Campbell table at speed (the rotating sector of ADR 0407 is not part of this
acceptance); a bladed hub meshed conformingly (the root is tied, D3); the second mesh of the bladed hub.

## Open questions for the maintainer

1. **BP2 is predicted to miss by its physics.** At one tenth of a mode's frequency the mode is amplified by `1/(1 - 0.01)`,
   so the response exceeds the static value by about 1.0 percent (1.02 percent on a cantilever beam, arithmetic 7) and the
   limit of 1 percent cannot hold with margin. Options: (a) a follow-up restates the clause at one twentieth of the frequency
   (estimate 0.25 percent) or as `|X(omega/10)| / X_0` against the modal amplification `sum_r s_r / (1 - 0.01 lambda_1 /
   lambda_r)` within 1e-3; (b) leave the clause as written and F-406 partial. Recommendation: (a), the second form, which
   checks the same superposition without a physical bias. Not taken here: it changes the acceptance (rule 6).

## Amendment 1 (2026-12-16): the gate run takes four shards, written before the run

The GATE row names `-f shards=8`, from the lead's message of 2026-12-16 on the maintainer's instruction of that day. The lead
withdrew that message the same day on the maintainer's later word ("keep four shards for the pending runs"). The registered
run is therefore dispatched as the brief says: `gh workflow run gate.yml --ref gate/f406-fan-rotor-campbell -f os=windows-latest
-f shards=4`. Nothing else in the GATE row or any other row changes. No gate run had been dispatched when this was written.

## Addendum 1: results of the author's runs (2026-12-16), before the registered run

These are the local runs of the new test file (brief, task 3) at 8ba396294 (the test, before rustfmt), not the registered
run; the registered run is the gate run of Addendum 2. Release, `--test-threads=2`, 48 s for the whole file
(`bladed_hub_sector_against_full_rotor` about 22 s: the full rotor has 17731 nodes and 53193 equations; no test is a heavy
record, so rule 7's two-minute line is not reached). Log `local_run1.log` in the scratch folder.

### Measured

| Id | Limit | Measured | Result |
|---|---|---|---|
| CB1 | holds | 17 speeds, 4 tracks, complete, 0 losses, `campbell.csv` 18 lines | met |
| CB2 | equal | 4 listed, 4 counted: order 4 at 313.965 rad/s (2998.1 rpm, 199.877 Hz), 5 at 245.918 (195.695 Hz), 6 at 202.658 (193.525 Hz), 7 at 172.561 (192.248 Hz), all track 0 | met |
| CB3 | 0 differ | 0 differ: 188.832747, 591.274531, 1283.053578, 1834.966925 Hz (ADR 0852 FB3's numbers) | met |
| CB4 | `<= 1e-2` | tracks 0 to 3: 3.71e-5, 7.37e-6, 3.55e-5, 5.38e-5 (S_meas 1.728158, 3.097758, 14.934921, 26.124693) | met |
| CB5 | `-1 <= S <= K_n(e)` | 1.728 <= 2.119; 3.098 <= 11.57; 14.93 <= 32.56; 26.12 <= 66.37 | met |
| CB6 | `<= 1e-2` | orders 4 to 7: 5.27e-8, 1.18e-6, 6.41e-7, 6.07e-7 | met |
| CB7 | `< 5e-2`; `>= 2` | M1 208.011621 Hz, M2 205.466620 Hz at 4000 rpm: 1.22e-2; 4416 / 1056 = 4.18 | met |
| HB0 | holds | root theta -0.65774 to 0 rad (sector 0.89760), z 0.00200 to 0.01885 m, 113 of 113 root nodes projected | met |
| HB1 | equal; `<= 1e-6` | 14 below the cut-off 1269.207986 Hz, the full rotor's 15th 1269.209256 Hz; 4.49e-10 | met |
| BP1 | `<= 1e-2` | 1.63e-6 (tip 3.791574e-5 m against 3.791580e-5 m per Pa, at 199.8766 Hz, crossing 313.965 rad/s) | met |
| BP2 | `<= 1e-2` | 1.0238e-2 (7.547048e-7 m against the static 7.470565e-7 m per Pa) | **missed** (predicted: estimate 1.02e-2) |
| DOC1 | holds | section of 1244 bytes, none of the four phrases missing | met |
| D0 | empty | no file under `crates/*/src`, no golden, hash table or existing test changed (`git diff --stat ed79c1f70..HEAD`) | met |
| NC1 | `>= 5e-2` | 0.2665 | met |
| NC2 | `>= 1e-5` | 3.03e-6 (k = 0 185.798880 Hz, k = 1 185.799444 Hz) | **missed** |
| NC3 | `>= 0.3` | 0.5000 | met |

NC2's miss: the hub ring (3 mm, its bore held) is stiffer than estimated, and the blade family splits by only 3.0e-6 over the
harmonic indices (185.79888 to 185.80174 Hz). HB1 (4.5e-10) still tells the harmonics apart, with a ratio of 6700 to the
split, and MU5 (the wrong harmonic) is caught at 6.8e-6. The registered control row is nevertheless a miss and stays one.

### Mutations (scratch copy from `git archive`, one test each)

| Id | Caught by | Measured |
|---|---|---|
| MU1 (committed) | `campbell_blade_from_file`, CB4 | 0.21, 0.11, 0.026, 0.015 on tracks 0 to 3 |
| MU2 | **not caught** | speed 0 by the operator path gives the same bits as `modal_analysis` |
| MU3 | `campbell_blade_from_file`, CB2 | 0 listed, 4 counted |
| MU4 | `blade_passing_resonance`, BP1 (and NC3) | 1.0000; NC3 1.6e-6 |
| MU5 | `bladed_hub_sector_against_full_rotor`, HB1 | 6.84e-6 |

The first attempt at MU2 to MU5 did not apply them (the script's `write_text(newline=)` is not in this Python; it stopped
before writing), so those runs tested unmutated code and are void; the runs above are the first with each mutation applied,
each checked by the script's "applied" line. MU1 was applied from the committed patch.

### Deviations

- `cargo fmt -p rcfd-api --check` fails on this machine before formatting anything (Windows "filename or extension is too
  long", os error 206, from the crate's many test files); `rustfmt --edition 2021 --check` was run on the one Rust file this
  work adds (with the repository's `rustfmt.toml`) and is clean after one rustfmt pass (25e56385f).
- The page's first wording ("Nothing is validated against a measured blade") lacked DOC1's phrase; the page, not the check,
  was corrected in 25e56385f before any run of DOC1 counted (the local run already read the corrected page).
- `docs_site` and the existing tests are left to the gate (the brief limits local runs).

### Size

Size (agent, actual): partial; 1; 0; 1; 185000

### Decision by the registered rule (to be confirmed by the registered run)

Partial: BP2 missed (as predicted), NC2 missed, MU2 not caught. Every other row met locally.

### For the lead: roadmap entries

> F-406 status: partial.

> ADR 1118, 2026-12-16, partial: the blade of F-387 from a solid case file with [rotating] gives its Campbell table from rest to 4000 rpm (bits of F-387 at rest, slopes within 5.4e-5 of the Rayleigh quotients and inside -1 and the flap bounds, crossings of orders 4 to 7 listed and within 1.2e-6 of direct solves, M2 against M1 1.2 percent at 4000 rpm), the bladed hub of 7 tied blades equals the full rotor within 4.5e-10 and the resonance at the order-4 crossing equals the modal estimate within 1.6e-6; at one tenth of the frequency the response is 1.02 percent above static (limit 1 percent, a predicted physical miss) and the control NC2 missed (harmonic split 3.0e-6, limit 1e-5).

> Gap: Missing: the response at one tenth of the frequency within 1 percent of the static value (measured 1.02 percent; mode 1 alone is amplified by 1/(1 - 0.01), so the clause cannot hold with margin as written: ADR 1118 question 1). Not covered: Coriolis, a measured blade, a conformingly meshed hub.

> Follow-up "Fan rotor demonstration: the response below resonance against the modal amplification", deps F-406: Every limit not stated here is registered in the ADR before the run. On the blade and crossing of ADR 1118 (track 0, engine order 4, zeta = 0.01), the tip amplitude at one tenth of the frequency divided by the static tip amplitude equals the modal amplification sum_r s_r / (1 - 0.01 lambda_1 / lambda_r) + s_res (s_r the modes' shares of the static tip vector, s_res that of the static correction) within 1e-3, and at one twentieth of the frequency the amplitude is within 0.5 percent of the static value.

The same entries are in `docs/roadmap/proposals/1118-F-406.json` (`python scripts/roadmap_proposals.py check --start 1185`:
F-406 todo to partial, gap set; F-1185 new).

## Addendum 2: the registered run (2026-12-16)

The full gate, run 49821646470 (https://github.com/c4ss/rcfd/actions/runs/49821646470), on 624db34d0 (the code of 25e56385f
and the mutation patch of 9084eafbe; the commits after them are this ADR and the proposal), dispatched once with
`-f os=windows-latest -f shards=4` (amendment 1). The branch `gate/f406-fan-rotor-campbell` was deleted from origin after the
run was read. Its result: failure in all four shards, 6850 passed, 7 failed, 1917 ignored. The base run 49646095945 at
c7260ba40: 6848 passed, 4 failed, 1917 ignored.

Failed in the base (and again here): `feature_registry_f1112` and `feature_registry_f1113`
`z3c_solid_files_accepted_and_no_violation`, `sa_beam_opt_ins_default_f672_bits` `b_m_the_record_of_main`, the rcfd-studio unit
test `view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn`.

Failed here and not in the base:

- `si_fan_rotor_f406` `blade_passing_tenth_frequency`: "BP2 ... 1.0238e-2, limit <= 1e-2", this work's predicted miss.
- `si_fan_rotor_f406` `bladed_hub_sector_against_full_rotor`: "NC2 ... 3.0325e-6, limit >= 1e-5", this work's miss of a
  control (HB0 and HB1 are in the same test; the panic lists NC2 alone, so they were met).
- `write_new_f998` `n3_negative_control_a_shared_plain_write_is_read_partially` (rcfd-project): "N3: no partial read: Counts
  { full: 113, partial: 0, sharing: 0, absent: 1013, other: 0 }". Shown not to be this work's: it is a negative control
  that must catch, by timing, a reader thread reading a file part-written by a plain write (ADR 0834); here the readers saw
  only absent and full files. It runs only rcfd-project code and the standard library, and this work changes no file under
  any crate's `src/` and no file of rcfd-project (`git diff --stat ed79c1f70..624db34d0`: the new test, its patch, this
  ADR, the proposal, the reference fragment and the page). It passed in the base run.

The lines of this work's tests in the run's log: `campbell_blade_from_file ... ok`, `blade_passing_resonance ... ok`,
`doc_page_states_scope ... ok`, `bladed_hub_sector_against_full_rotor ... FAILED` (NC2), `blade_passing_tenth_frequency ...
FAILED` (BP2). The gate does not keep the printed rows of a passing test; the rows of the passing tests are those of
Addendum 1, from the same code. The failed tests' messages give the same numbers as Addendum 1 (BP2 1.0238e-2, NC2
3.0325e-6). The gate's process report has 54 failures, the base's 52 plus the two generated files this work leaves to the
lead (`docs/adr/index.md`, `docs/reference-data.md`); none of the others names this ADR or F-406.

| Row | Limit | Registered run | Result |
|---|---|---|---|
| CB1 to CB7, NC1 | as registered | `campbell_blade_from_file ... ok` | met |
| HB0, HB1 | as registered | `bladed_hub_sector_against_full_rotor` fails on NC2 alone | met |
| NC2 | `>= 1e-5` | 3.0325e-6 | missed |
| BP1, NC3 | as registered | `blade_passing_resonance ... ok` | met |
| BP2 | `<= 1e-2` | 1.0238e-2 | missed (predicted) |
| DOC1 | holds | `doc_page_states_scope ... ok` | met |
| D0 | empty | no `src`, golden, hash table or existing test changed | met |
| GATE | every new test ok, no failed test outside the base's | 2 of 5 new tests failed (BP2, NC2); one other failure outside the base (`write_new_f998` N3) shown not to be this work's | missed |

Local checks at the code head: `rustfmt --edition 2021 --check` of the new file clean (`cargo fmt -p rcfd-api --check`
cannot start here, os error 206); `cargo clippy -p rcfd-api --all-targets -- -D warnings` clean;
`python scripts/roadmap_proposals.py check docs/roadmap/proposals/1118-F-406.json --start 1185` passes;
`python scripts/process_report.py --check` names only the two generated files.

**Decision by the registered rule: partial.** BP2 missed (the predicted physical miss of question 1), the control NC2
missed, MU2 was not caught, and the GATE row missed on those two tests. Every other row was met in the registered run with
no amendment of a limit (amendment 1 changed only the shard count of the dispatch).

## Amendment 2 (2026-12-16): the two missed rows kept as ignored known-miss records

Written after the registered run (Addendum 2) and before any change of the test file, on the lead's message of 2026-12-16,
which gives the maintainer's word of that day: a missed check may be kept as an ignored known-miss record (rule 2), so that
the branch can merge. No limit, assertion or computation changes; the rows only move.

- **BP2** stays alone in its test, renamed `blade_passing_tenth_frequency_known_miss` and ignored with the reason "ADR 1118
  BP2 known miss: 1.0238e-2 against <= 1e-2 (mode 1 alone is amplified by 1/(1 - 0.01) at one tenth of its frequency)".
  Its limit `<= 1e-2` and its assertion are unchanged.
- **NC2** moves out of `bladed_hub_sector_against_full_rotor` into its own test `bladed_hub_harmonic_split_known_miss`,
  ignored with the reason "ADR 1118 NC2 known miss: 3.03e-6 against >= 1e-5 (the stiff hub ring barely couples the blades)".
  It builds the same sector (one shared function), solves `k = 0` and `k = 1` as before, and keeps the limit `>= 1e-5`.
  HB0 and HB1 stay in `bladed_hub_sector_against_full_rotor`, which keeps running.
- Diagnosis of NC2. The registration estimated a split of about 1e-3 without a computation, and that estimate was wrong.
  The measured numbers point to the reason. Tying the blade to the hub instead of clamping its root lowers the first
  frequency from 188.83 Hz to 185.80 Hz, so the hub's whole compliance moves it by 1.6e-2. The harmonic split is 3.0e-6,
  about 2e-4 of that effect. The ring is 3 mm thick against the blade's 0.85 mm, about 40 times stiffer in bending per
  unit width (cube of the thickness ratio), and its bore is held over its whole length. A root moment therefore deforms
  the ring only near its own blade, and little of it reaches the neighbours about 14 mm of arc away. The blades are nearly
  independent; the 1e-5 limit asked for a coupling this hub does not have. This is a diagnosis from the measured numbers
  and this geometry, not a separate computation.
- **No further gate run.** The split changes only this work's new test file. Its record is one local run of the file and one
  run of the committed mutation patch against `campbell_blade_from_file` (Addendum 3). MU2 stays recorded as not caught.

## Addendum 3: the known-miss records of amendment 2 (2026-12-16)

ec80a706c applies amendment 2 (9a223ef91, committed alone before it): `blade_passing_tenth_frequency_known_miss` (BP2) and
`bladed_hub_harmonic_split_known_miss` (NC2) are ignored with their measured numbers in the reason, their limits and
assertions unchanged. HB0 and HB1 stay in `bladed_hub_sector_against_full_rotor`. No limit and no computation changed. No
further gate run: the split changes only this work's own new test file, and the registered run is the one of Addendum 2.

- One local run of the file at ec80a706c (release, `CARGO_BUILD_JOBS=2`, log `local_run2.log`): 4 passed, 0 failed, 2
  ignored, 29 s. `campbell_blade_from_file`, `bladed_hub_sector_against_full_rotor`, `blade_passing_resonance` and
  `doc_page_states_scope` ok, with the same numbers as Addendum 1 (HB1 4.49e-10, BP1 1.63e-6, CB4 at most 5.38e-5).
- The committed patch once, on a `git archive` copy of ec80a706c, against `campbell_blade_from_file`: still caught, by CB4
  on all four tracks (0.21, 0.11, 0.026, 0.015).
- MU2 stays recorded as not caught.
- `rustfmt --check` of the file is clean, and `cargo clippy -p rcfd-api --all-targets -- -D warnings` is clean.
  `python scripts/roadmap_proposals.py check docs/roadmap/proposals/1118-F-406.json --start 1199` passes: F-406 todo to
  partial, follow-up F-1199.

The decision by the registered rule is unchanged: partial (BP2 and NC2 missed, MU2 not caught). The restatement of BP2
(question 1, option (a)) changes the item's acceptance and stays with the maintainer; nothing here acts on it.
